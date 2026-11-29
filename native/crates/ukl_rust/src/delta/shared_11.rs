//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_it`.
pub(super) unsafe fn id64b4f62672ed1c0(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z8; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 32];
	let t9 = words8(x1_0);
	let t10 = words8(x1_4);
	let t11 = words8(x1_8);
	let t12 = words8(x1_12);
	let t13 = words8(x1_16);
	let t14 = words8(x1_20);
	let t15 = words8(x1_24);
	for j in 0..32 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..32 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn id73a67147f72874d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = if92cded19cb8c3f2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `blk`.
#[inline]
pub(super) unsafe fn id82e3f7ba45cd0d0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = i004372f1b2c42eb8(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `phase_segments`.
pub(super) unsafe fn id8587fb2a02ca10e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>) {
	let [mut x3, mut x4, mut x5] = [Z8; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = ifcdb611415f47ad9(l, lid0, live, t2, t7, t4, t6);
	let t8 = Z8;
	let t9 = cgt_r(x2, t8);
	let t10 = live & t9;
	let mut t11: R<8> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14 = splat(1u32);
		let t15 = x2 - t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = x3 + t17;
		let t19: R<8> = lo(t18);
		let t20 = t13 + cat_w(t19, Z8);
		let t21 = lda_u32(t20, t10);
		let t22 = ix_on(t10, t0);
		let t23 = ld_u64(x1b as *const u8, t22, 64);
		let t24 = t16 * x2;
		let t25 = x3 + t24;
		let t26: R<8> = lo(t25);
		let t27 = t23 + cat_w(t26, Z8);
		let t28 = lda_u32(t27, t10);
		let t29 = i7ab19e01a7c3131e(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(0i32 as u32);
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = live & t11;
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = t37 * x2;
		let t39 = t36 + t38;
		let t40: R<8> = lo(t39);
		let t41 = t34 + cat_w(t40, Z8);
		let t42 = splat(0i32 as u32);
		sta_u32(t41, t32, t42);
		live = live & !t32;
	}
	if any(&live) {
		let t43 = splat(0i32 as u32);
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t46, 40);
			let t48 = clt_r(x5, t47);
			let t49 = t44 & t48;
			let mut t50: R<8> = t48;
			if any(&t49) {
				let t51 = ceq_r(x5, x2);
				let t52 = t49 & !t51;
				let mut t53: R<8> = t51;
				if any(&t52) {
					let t54 = ix_on(t52, t0);
					let t55 = ld_u64(x1b as *const u8, t54, 64);
					let t56 = splat(4u32);
					let t57 = t56 * x5;
					let t58 = x3 + t57;
					let t59: R<8> = lo(t58);
					let t60 = t55 + cat_w(t59, Z8);
					let t61 = lda_u32(t60, t52);
					let t62 = ix_on(t52, t0);
					let t63 = ld_u64(x1b as *const u8, t62, 64);
					let t64 = t56 * x2;
					let t65 = x3 + t64;
					let t66: R<8> = lo(t65);
					let t67 = t63 + cat_w(t66, Z8);
					let t68 = lda_u32(t67, t52);
					let t69 = i7ab19e01a7c3131e(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = t44 & t50;
			if !any(&t44) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = t73 * x5;
			let t75 = x3 + t74;
			let t76: R<8> = lo(t75);
			let t77 = t72 + cat_w(t76, Z8);
			let t78 = lda_u32(t77, t44);
			let t79 = i2d2c7354e7de19b9(l, lid0, t44, x0b, x0i, t78);
			let t80 = x4 + t79;
			x4 = bsl_r(t44, t80, x4);
			let t81 = t44 & live;
			let t82 = splat(1u32);
			let t83 = x5 + t82;
			let t84 = x5;
			x5 = t83;
		}
		let t85 = splat((-1i32) as u32);
		let t86: R<8> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t85[r]))));
		let t87 = splat(1i32 as u32);
		let t88: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r]))));
		let t89 = t86 | t88;
		let t90 = live & t89;
		if any(&t90) {
			i693e3b88f5681bfc(l, lid0, t90, x1b, x1i, 1u32);
		}
		let t91 = splat((-1i32) as u32);
		let t92: R<8> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r]))));
		let mut t93 = Z8;
		let t94 = live & t92;
		let t95 = live & !t92;
		{
			let t96 = splat((-1i32) as u32);
			t93 = bsl_r(t94, t96, t93);
		}
		{
			let t97: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r]))));
			let mut t98 = Z8;
			let t99 = t95 & t97;
			let t100 = t95 & !t97;
			{
				t98 = bsl_r(t99, t87, t98);
			}
			{
				t98 = bsl_r(t100, x4, t98);
			}
			t93 = bsl_r(t95, t98, t93);
		}
		let t101 = ix_on(live, t0);
		let t102 = ld_u64(x1b as *const u8, t101, 64);
		let t103 = ix_on(live, t0);
		let t104 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t103, 64);
		let t105 = splat(4u32);
		let t106 = t105 * x2;
		let t107 = t104 + t106;
		let t108: R<8> = lo(t107);
		let t109 = t102 + cat_w(t108, Z8);
		sta_u32(t109, live, t93);
	}
}

/// `merge_ranges_inner`.
pub(super) unsafe fn id8adf119b7f38376(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = id3e580d9edf3d164(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat(8u32);
		let t34 = t32 + t33;
		let t35 = clt_r(x9, t34);
		let t36 = live & t35;
		if any(&t36) {
			let t37 = id3e580d9edf3d164(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i95f354e845394004(l, lid0, t36, x12, t37);
			if5114494c755a9fb(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = t41 * t42;
		let t44 = clt_r(x9, t43);
		let t45 = live & t44;
		if any(&t45) {
			let t46 = i208733703cf6c2c5(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = ifcdb611415f47ad9(l, lid0, t45, t48, t1, t50, t52);
			i6355af2bdfeaf555(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `rr_of`.
pub(super) unsafe fn id8ae0fef815d7d2c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>, x3: R<16>, x4: R<16>, x5: R<16>) -> [[u8; 168]; 32] {
	let mut x6 = [[0u8; 168]; 32];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words8(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words8(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = words8(t1);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t6[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t7 = x4 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t8 = lda_u32(t7, live);
		let t9 = words8(t1);
		stj_u32(live, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 168));
		let t10 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `delta_work`.
pub(super) unsafe fn id92fc9a4024f45f1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let [mut x1, mut x2] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z16;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `delta_sort_again`.
pub(super) unsafe fn id97c268fb67d6501(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = t2 & live;
	if any(&t3) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = t4 * x3;
	let t6: R<8> = lo(x1);
	let t7 = x0 + cat_w(t6, Z8);
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = x1 + t8;
	let t10: R<8> = lo(t9);
	let t11 = x0 + cat_w(t10, Z8);
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = t12 ^ t13;
	sta_u32(t11, live, t14);
	let t15 = t4 * x3;
	res = clt_r(t15, x2);
	return res;
}

/// `sk_ranks_made`.
pub(super) unsafe fn id9d1d6a7dbdbe4aa(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = splat(x1);
		let t1 = i49542cd2063b140d(l, lid0, live, x0, t0);
		let t2 = x0 + splat64(80u64);
		let t3 = t2 + splat64(x1 as u64);
		let t4 = splat(t1 as u32);
		sta_u8(t3, live, t4);
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t6 = x0 + splat64(8u64);
	let t7 = splat64(3u64);
	sta_u64(t6, live, t7);
	let t8 = x0 + splat64(16u64);
	let t9 = splat64(18446744073709551615u64);
	sta_u64(t8, live, t9);
}

/// `reach`.
pub(super) unsafe fn ida023589e87e34fb(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: u32, x2: R<16>) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = t0 & live;
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: R<8> = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = ibb399f5c8f3860c7(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `merge_seal_inner`.
pub(super) unsafe fn ida0b1f021c775662(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = i3a9ca5f6474f16e3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = !t21;
		let t23 = live & t22;
		if any(&t23) {
			i67f4ae80ef405d75(l, lid0, t23, t10.as_ptr() as *const u8, 0u32, x12);
		}
		let t24 = splat64(0u64);
		ia12e390cc47d679f(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, t24);
	}
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ida25a73044482f61(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn ida431089d35d8f60(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_count_items_n`.
pub(super) unsafe fn ida79c5b0ee1d25d2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x7_12, mut x6_36] = [Z8; 2];
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `sk_label_remove`.
pub(super) unsafe fn idad60df83581d517(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, mut x2: R<16>) {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		return;
	}
	x3 = i2949c9afe1bb9537(l, lid0, live, x0, x1);
	let t3 = x0 + splat64(18768u64);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = t7 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t8, live);
	let t9 = lt64(x2, x4);
	let mut t10 = Z16;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = x0 + splat64(18768u64);
	let t14: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t15: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t16 = cat_w(t14, t15);
	let t17 = t13 + t16;
	let t18 = t17 + splat64(0u64.wrapping_mul(8u64));
	let t19 = lda_u64(t18, live);
	let t20 = ne64(t19, x1);
	let t21 = eq64(x2, splat64(0u64));
	let t22 = t20 | t21;
	let t23 = t22 & live;
	if any(&t23) {
		return;
	}
	let t24 = x0 + splat64(64u64);
	let t25 = lda_u64(t24, live);
	let t26 = splat64(2u64) * x4;
	let t27 = t26 * x2;
	let t28 = x2 * x2;
	let t29 = t27 - t28;
	let t30 = t25 - t29;
	sta_u64(t24, live, t30);
	let t31 = x0 + splat64(18768u64);
	let t32: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t33: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t34 = cat_w(t32, t33);
	let t35 = t31 + t34;
	let t36 = t35 + splat64(1u64.wrapping_mul(8u64));
	let t37 = lda_u64(t36, live);
	let t38 = t37 - x2;
	sta_u64(t36, live, t38);
	let t39 = eq64(x4, x2);
	let t40 = t39 & live;
	if any(&t40) {
		let t41 = x0 + splat64(72u64);
		let t42 = lda_u64(t41, live);
		let t43 = t42;
		let t44 = t42 + splat64(1u64);
		sta_u64(t41, live, t44);
	}
}

/// `sort_items`.
pub(super) unsafe fn idafc51b2bb995be7(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i5b2de6dd9ee34bbf(l, lid0, live, x0b, x0i);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = Z8;
		return res;
	}
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = t5 + splat64(8u64);
	let t7 = Z8;
	sta_u32(t6, live, t7);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b as *const u8, t8, 64);
	let t10 = splat(12u32);
	i32d7399e96adb9dd(l, lid0, live, t9, t10);
	let t11 = ix_on(live, t3);
	let t12 = ld_u64(x1b as *const u8, t11, 64);
	let t13 = splat(24u32);
	i32d7399e96adb9dd(l, lid0, live, t12, t13);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = splat(32u32);
	i32d7399e96adb9dd(l, lid0, live, t15, t16);
	let t17 = iota(x0i);
	let t18 = ix_on(live, t17);
	res = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t18, 40);
	return res;
}

/// `merge_ranges_items_inner`.
pub(super) unsafe fn idb00e39322095bbd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8ab3a22291c6548d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_start`.
pub(super) unsafe fn idb3c8722a4eaf2f9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>, x4: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = x0 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64);
		let t5 = lda_u32(t4, t2);
		t1 = bsl_r(t2, t5, t1);
	}
	if any(&t3) {
		let t6 = i2e6e3deea1f06701(l, lid0, t3, x1);
		let t7 = splat(8u32);
		let t8 = t7 * x3;
		let t9 = splat(x4);
		let t10 = t8 + t9;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = t6 + t12;
		let t14: R<8> = lo(t13);
		let t15 = x0 + cat_w(t14, Z8);
		let t16 = lda_u32(t15, t3);
		t1 = bsl_r(t3, t16, t1);
	}
	res = t1;
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn idb7d0d1b3e2b3bad(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: R<16>) -> R<16> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = i07243da93d941e07(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat64(8u64) * x1;
	let t2 = splat64(t0) + t1;
	let t3 = cat_w(live, live);
	let t4 = t2 & t3;
	let t5 = splat64(a0 as usize as u64) + t4;
	res = lda_u64(t5, live);
	return res;
}

/// `room_of_room_of_inner`.
pub(super) unsafe fn idbc2190c3c655dee(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<16>; 8] = [Z16; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x22, mut x23] = [Z8; 4];
	let [mut x15, mut x16, mut x17, mut x18, mut x20, mut x27] = [Z16; 6];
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
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x16, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x17, splat(u32::MAX));
	let t25 = splat64(arg0 as usize as u64);
	let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t25, t26);
	let t27 = addrs_w(x18, splat(u32::MAX));
	let t28 = splat64(0u64);
	x20 = t28;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t29 = (x21 as u64).wrapping_mul(8u64) as usize / 8;
		x19[t29] = t28;
		let t30 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = ied47ec8e8577e8b9(l, lid0, splat(u32::MAX), x16);
	x23 = i5666b9a2c516bdc8(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t31 = live;
	loop {
		let t32 = iota(x24);
		let t33 = clt_r(t32, x22);
		t31 = t31 & t33;
		if !any(&t31) { break; }
		let t34 = ia0d700dcf43897d7(l, lid0, t31, x16, t32);
		let t35: R<8> = lo(t34);
		id11dcf12b57bb2bd(l, lid0, t31, x15, t35, &mut x19);
		let t36 = t31 & live;
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t37 = live;
	loop {
		let t38 = iota(x25);
		let t39 = clt_r(t38, x23);
		t37 = t37 & t39;
		if !any(&t37) { break; }
		let t40 = iafc81fcee4180d9b(l, lid0, t37, arg0, x17, t38);
		let t41: R<8> = lo(t40);
		let t42 = x20 + cat_w(t41, Z8);
		x20 = bsl_w(t37, t42, x20);
		let t43 = t37 & live;
		x25 = x25.wrapping_add(x10);
	}
	x20 = i1edbd17857f92c9f(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		if !(x26 < 8u32) { break; }
		let t44 = (x26 as u64).wrapping_mul(8u64) as usize / 8;
		x27 = i1edbd17857f92c9f(l, lid0, 0u32, x19[t44], x9, x10, arg8);
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else {
			let t45 = iota(x9);
			let t46 = ceq_r(t45, t0);
			let t47 = live & t46;
			{
				let t48 = x27 + x20;
				let t49 = x18 + splat64(320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64);
				let t50: [usize; 32] = core::array::from_fn(|j| t27[j].wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64) as u64 as usize));
				sta_u64(t49, t47, t48);
			}
		}
		let t51 = x26;
		x26 = x26.wrapping_add(1u32);
	}
}

/// `atom_hash`.
pub(super) unsafe fn idbe05e31f5bbf80a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<16> {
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
		let t5 = ia50c3f816e6aca9e(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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

/// `same_cols`.
pub(super) unsafe fn idcd04cb591c3a17b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: R<8>, x3: R<16>, x4: R<8>, x5: u32) -> R<8> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat64(arg0 as usize as u64);
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = i0ab755b231253cb0(l, lid0, t0, t2, t3, x2, t4);
		let t6 = splat(x6);
		let t7 = i3030b5bb4997407d(l, lid0, t0, x3, x4, t6);
		let t8 = ne64(t5, t7);
		let t9 = t0 & t8;
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t0 & live;
		let t12 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = live & !live;
	}
	res
}

/// `row_blob`.
pub(super) unsafe fn idd254c62585135ff(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: R<16>, x3: R<8>, x4: u32, x5b: *const u8, x5i: u32) -> R<8> {
	let mut x6: [R<16>; 4] = [Z16; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat(x4.wrapping_add(x7));
		let t1 = i3030b5bb4997407d(l, lid0, live, x2, x3, t0);
		let t2 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t2] = bsl_w(live, t1, x6[t2]);
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i66a74e16a4acd5e5(l, lid0, live, arg0, x1, &mut x6, x5b, x5i);
	return res;
}

/// `order_open_inner`.
pub(super) unsafe fn idd3026d826a6aa1a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 128]; 32];
	let mut x8: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x11 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie9a57a23f1c271f6(l, lid0, live, arg0, arg1, arg2);
		let t11 = words8(live);
		for j in 0..32 { if t11[j] != 0 { core::ptr::copy(((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
		let t12 = splat64(arg0 as usize as u64);
		let t13 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = id82e3f7ba45cd0d0(l, lid0, live, t12, t13);
		let t14 = addrs_w(x11, live);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *const u8, t16, 128);
		let t18 = ix_on(live, t15);
		let t19 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t18, 128);
		let t20 = splat(4u32);
		let t21 = t20 * t19;
		let t22 = t17 + t21;
		let t23 = i9bdc1edb2a5f7dd7(l, lid0, live, x11);
		let t24 = t22 + t23;
		let t25 = cat_w(lo(t24), Z8);
		let t26 = i8f193d3a8e64f642(l, lid0, live, arg5, 1u32, t25);
		let t27 = !t26;
		let t28 = live & t27;
		{
			live = live & !t28;
		}
		if any(&live) {
			i557948453b9eba55(l, lid0, live, x11);
			let t29 = ie9a57a23f1c271f6(l, lid0, live, arg0, arg1, arg2);
			let t30 = words8(live);
			for j in 0..32 { if t30[j] != 0 { core::ptr::copy(((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
			let t31 = ix_on(live, t15);
			let t32 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t31, 128);
			let t33 = ix_on(live, t15);
			let t34 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t33, 128);
			let t35: R<8> = lo(t34);
			let t36 = x11 + cat_w(t35, Z8);
			sta_u32(t36, live, t32);
			let t37 = ix_on(live, t15);
			let t38 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t37, 128);
			let t39 = ix_on(live, t15);
			let t40 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t39, 128);
			let t41 = t40 + t20;
			let t42: R<8> = lo(t41);
			let t43 = x11 + cat_w(t42, Z8);
			sta_u32(t43, live, t38);
			x12 = 0u32;
			loop {
				if !(x12 < 4u32) { break; }
				let t44 = ix_on(live, t15);
				let t45 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x12 as u64).wrapping_mul(4u64) as usize) as *const u8, t44, 128);
				let t46: R<8> = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(65535))));
				let t47 = ix_on(live, t15);
				let t48 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t47, 128);
				let t49: R<8> = lo(t48);
				let t50 = x11 + cat_w(t49, Z8);
				let t51 = t50 + splat64(8u64);
				let t52 = t51 + splat64(2u32.wrapping_mul(x12) as u64);
				sta_u16(t52, live, t46);
				let t53 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t54 = ix_on(live, t15);
			let t55 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t54, 128);
			let t56 = ix_on(live, t15);
			let t57 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t56, 128);
			let t58 = splat(24u32);
			let t59 = t57 + t58;
			let t60: R<8> = lo(t59);
			let t61 = x11 + cat_w(t60, Z8);
			sta_u32(t61, live, t55);
			let t62 = ix_on(live, t15);
			let t63 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t62, 128);
			let t64 = ix_on(live, t15);
			let t65 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t64, 128);
			let t66 = splat(28u32);
			let t67 = t65 + t66;
			let t68: R<8> = lo(t67);
			let t69 = x11 + cat_w(t68, Z8);
			sta_u32(t69, live, t63);
			let t70 = ix_on(live, t15);
			let t71 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t70, 128);
			i32d7399e96adb9dd(l, lid0, live, x11, t71);
		}
	}
}

/// `layer_part`.
pub(super) unsafe fn idd926cf15fa8fb1a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 64);
	x2 = if47e88e206054137(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 64);
	x3 = i5c582d5f67deb08d(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = Z8;
		let t11 = i9f4b759c72a7bdff(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = t5 & t12;
		{
			let t14 = splat(1u32);
			let t15 = x5 + t14;
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = t5 & !t12;
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = live & t17;
	let mut t19: R<8> = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 64);
		let t22 = Z8;
		let t23 = i9f4b759c72a7bdff(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = Z8;
	let t26 = live & t19;
	let t27 = live & !t19;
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

/// `semi_group`.
pub(super) unsafe fn idda208f2ecf87e7f(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<16>, x4: R<16>, x5: R<16>, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x13, mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z8; 28];
	let [mut x26, mut x42] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = i1342fd8d5b74d6d7(l, lid0, splat(u32::MAX), arg2);
	let t1 = iaf8bcdaacbd8d65e(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let t4 = ne64(x5, splat64(0u64));
	let t5 = splat(if (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
	x13 = t4 & t5;
	let t6 = i103b69312cabe75e(l, lid0, arg0, t0.as_ptr());
	let t7 = i103b69312cabe75e(l, lid0, arg0, t1.as_ptr());
	let t8: u32;
	if x12 {
		let t9 = iota(0u32);
		let t10 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t9, 24);
		let t11 = words8(t10);
		t8 = { let j = 0usize; t11[j] };
	} else {
		t8 = 0u32;
	}
	x16 = t8;
	let mut t12 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t13 = splat(if x12 { u32::MAX } else { 0 });
		if (x12) {
			let t14 = iota(0u32);
			let t15 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t14, 24);
			t13 = R(core::array::from_fn(|r| vceqzq_u32(t15[r])));
		}
		t12 = x13 | t13;
	}
	let mut t16 = Z8;
	let t17 = !t12;
	if any(&t12) {
		let t18 = iota(0u32);
		let t19 = ix_on(t12, t18);
		let t20 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t19, 24);
		t16 = bsl_r(t12, t20, t16);
	}
	{
		let t21 = Z8;
		t16 = bsl_r(t17, t21, t16);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t24, 24);
		t23 = R(core::array::from_fn(|r| vceqzq_u32(t25[r])));
	}
	x18 = t23;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t26 = Z8;
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29 = clt_r(t27, t28);
		if !all(&t29) { break; }
		x24 = ife2fde5377374ec4(l, lid0, splat(u32::MAX), arg0, t6.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: R<8> = t31;
		if any(&t31) {
			let t33 = ifd650e6168e014b1(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
			let t34 = splat(0i32 as u32);
			let t35 = cne_r(t33, t34);
			t32 = bsl_r(t31, t35, t32);
		}
		let mut t36 = Z8;
		let t37 = !t32;
		{
			let t38 = splat(1u32);
			t36 = bsl_r(t32, t38, t36);
		}
		{
			t36 = bsl_r(t37, t26, t36);
		}
		x20 = x20 + t36;
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42 = clt_r(t40, t41);
		t39 = t39 & t42;
		if !any(&t39) { break; }
		x24 = ife2fde5377374ec4(l, lid0, t39, arg0, t6.as_ptr() as *const u8, 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = t39 & t44;
		let mut t46: R<8> = t44;
		if any(&t45) {
			let t47 = ifd650e6168e014b1(l, lid0, t45, arg0, arg2, x2, x24, &mut x23);
			let t48 = splat(0i32 as u32);
			let t49 = cne_r(t47, t48);
			t46 = bsl_r(t45, t49, t46);
		}
		let mut t50 = Z8;
		let t51 = t39 & t46;
		let t52 = t39 & !t46;
		{
			let t53 = splat(1u32);
			t50 = bsl_r(t51, t53, t50);
		}
		{
			t50 = bsl_r(t52, t26, t50);
		}
		let t54 = x20 + t50;
		x20 = bsl_r(t39, t54, x20);
		let t55 = t39 & live;
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		let t58 = clt_r(x25, x17);
		t57 = t57 & t58;
		if !any(&t57) { break; }
		let mut t59 = Z8;
		let t60 = t7.as_ptr() as *const u8;
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i4a62810212f17c5a(l, lid0, t57, arg0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(0i32 as u32);
		let t64 = ceq_r(x27, t63);
		let t65 = t57 & t64;
		if any(&t65) {
			t59 = t59 | t65;
		}
		let t66: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r])));
		if any(&t66) {
			let mut t67 = Z8;
			let t68 = t66 & x13;
			let t69 = t66 & !x13;
			{
				let t70 = splat(1u32);
				t67 = bsl_r(t68, t70, t67);
			}
			{
				t67 = bsl_r(t69, t26, t67);
			}
			let t71 = x21 + t67;
			x21 = bsl_r(t66, t71, x21);
			let t72 = x18 & t66;
			if any(&t72) {
				let t73 = splat64(0u64);
				let t74 = i832d62b385ebbeb9(l, lid0, t66, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t63, 0u64 as u64 as usize as *const u8, t26, t73, t26, x19);
				let t75 = x20 + t74;
				x20 = bsl_r(t66, t75, x20);
			}
		}
		let t76 = t57 & live;
		let t77 = splat(x7);
		let t78 = x25 + t77;
		x25 = bsl_r(t76, t78, x25);
	}
	let t79 = i72356638ef934b81(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t79);
	let t80 = i72356638ef934b81(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t80);
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		let t81 = ceq_r(t56, t26);
		let t82 = live & t81;
		{
			let t83: R<8>;
			if x12 {
				t83 = ic48c7e3fafdc96e4(l, lid0, t82, x3, x20);
			} else {
				t83 = splat(4294967295u32);
			}
			let t84 = bits(&t82);
			if t84 != 0 {
			    let j = 31 - t84.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t83)[j]);
			}
			let mut t85 = Z8;
			let t86 = t82 & x13;
			let t87 = t82 & !x13;
			if any(&t86) {
				let t88 = ic48c7e3fafdc96e4(l, lid0, t86, x5, x21);
				t85 = bsl_r(t86, t88, t85);
			}
			{
				let t89 = splat(4294967295u32);
				t85 = bsl_r(t87, t89, t85);
			}
			let t90 = bits(&t82);
			if t90 != 0 {
			    let j = 31 - t90.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t85)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t91 = splat(4294967295u32);
		x35 = t91;
		let t92 = iota(x34);
		let t93 = splat(x16);
		let t94 = clt_r(t92, t93);
		let mut t95 = Z8;
		let t96 = !t94;
		if any(&t94) {
			let t97: R<8>;
			let t98 = bits(&t94);
			if t98.count_ones() <= 2 {
				let mut t99 = [0u32; 32];
				let mut t100 = t98;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t102 = splat(x34.wrapping_add(j as u32));
					let t103 = ifce72b98f3ab01f2(l, lid0, splat(u32::MAX), arg0, t101, t102);
					t99[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t97 = regs8(t99);
			} else {
				t97 = ife2fde5377374ec4(l, lid0, t94, arg0, t6.as_ptr() as *const u8, 0u32, t92);
			}
			t95 = bsl_r(t94, t97, t95);
		}
		{
			t95 = bsl_r(t96, t91, t95);
		}
		x36 = t95;
		let t104 = cne_r(x36, t91);
		let mut t105 = Z8;
		let t106 = !t104;
		if any(&t104) {
			let t107 = ifd650e6168e014b1(l, lid0, t104, arg0, arg2, x2, x36, &mut x35);
			t105 = bsl_r(t104, t107, t105);
		}
		{
			let t108 = splat(0i32 as u32);
			t105 = bsl_r(t106, t108, t105);
		}
		x37 = t105;
		let t109 = splat(0i32 as u32);
		let t110 = cne_r(x37, t109);
		let mut t111 = Z8;
		let t112 = !t110;
		{
			let t113 = splat(1u32);
			t111 = bsl_r(t110, t113, t111);
		}
		{
			t111 = bsl_r(t112, t26, t111);
		}
		let t114 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t111, x6, x7, arg8);
		let t115 = iota(0u32);
		x38_0 = ld_u32((t114.as_ptr() as *const u8) as *const u8, t115, 8);
		x38_4 = ld_u32((t114.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t116 = cne_r(x37, t109);
		let t117 = splat(x19);
		let t118 = ceq_r(x37, t117);
		let t119 = t116 & t118;
		let mut t120 = Z8;
		let t121 = !t119;
		{
			let t122 = splat(1u32);
			t120 = bsl_r(t119, t122, t120);
		}
		{
			t120 = bsl_r(t121, t26, t120);
		}
		let t123 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t120, x6, x7, arg8);
		x39_0 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t115, 8);
		x39_4 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t124 = cne_r(x37, t109);
		let t125 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t126 = t124 & t125;
		if any(&t126) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t127 = splat(x28);
				let t128 = t127 + x30;
				let t129 = t128 + x38_0;
				let t130 = splat64(arg0 as usize as u64);
				let t131 = splat(x40);
				let t132 = ie12fbb1174c4738f(l, lid0, t126, t130, x35, x36, t131);
				i06021d0416643402(l, lid0, t126, x3, t129, x40, t132);
				let t133 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t134 = splat(x28);
			let t135 = t134 + x30;
			let t136 = t135 + x38_0;
			i60a6117cd69cc18e(l, lid0, t126, x3, t136, x37);
		}
		let t137 = cne_r(x37, t109);
		let t138 = splat(x19);
		let t139 = ceq_r(x37, t138);
		let t140 = t137 & t139;
		if any(&t140) {
			let t141 = x31 + x39_0;
			let t142 = splat64(arg0 as usize as u64);
			let t143 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t144 = ie12fbb1174c4738f(l, lid0, t140, t142, x35, x36, t143);
			id4c2b826c05cae72(l, lid0, t140, x4, t141, t144);
		}
		x30 = x30 + x38_4;
		x31 = x31 + x39_4;
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t145 = splat(x41);
		let t146 = clt_r(t145, x17);
		if !any(&t146) { break; }
		x42 = splat64(0i64 as u64);
		let t147 = iota(x6.wrapping_add(x41));
		let t148 = splat(u32::MAX);
		let t149 = t7.as_ptr() as *const u8;
		let t150 = t1.as_ptr();
		let t151 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i4a62810212f17c5a(l, lid0, t148, arg0, t149, 0u32, t150, t151, t147, &mut x42);
		let t152 = splat(1i32 as u32);
		let t153 = ceq_r(x43, t152);
		let t154: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t153[r])));
		let t155 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t156 = cne_r(t154, t155);
		let mut t157 = Z8;
		let t158 = !t156;
		{
			t157 = bsl_r(t156, t152, t157);
		}
		{
			let t159 = splat((-1i32) as u32);
			t157 = bsl_r(t158, t159, t157);
		}
		x44 = t157;
		let t160 = splat(0i32 as u32);
		let t161 = cne_r(x43, t160);
		let t162 = x18 & t161;
		let mut t163 = Z8;
		let t164 = !t162;
		if any(&t162) {
			let t165 = splat64(0u64);
			let t166 = ifee31252a6f6012c(l, lid0, t162, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t26, t165, t26, x19);
			t163 = bsl_r(t162, t166, t163);
		}
		{
			t163 = bsl_r(t164, t26, t163);
		}
		x45 = t163;
		let t167 = cne_r(x43, t160);
		let t168 = x13 & t167;
		let mut t169 = Z8;
		let t170 = !t168;
		{
			let t171 = splat(1u32);
			t169 = bsl_r(t168, t171, t169);
		}
		{
			t169 = bsl_r(t170, t26, t169);
		}
		let t172 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t169, x6, x7, arg8);
		let t173 = iota(0u32);
		x46_0 = ld_u32((t172.as_ptr() as *const u8) as *const u8, t173, 8);
		x46_4 = ld_u32((t172.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t174 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t174.as_ptr() as *const u8) as *const u8, t173, 8);
		x47_4 = ld_u32((t174.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t175 = splat(x19);
		let t176 = ceq_r(x44, t175);
		let mut t177 = Z8;
		let t178 = !t176;
		{
			t177 = bsl_r(t176, x45, t177);
		}
		{
			t177 = bsl_r(t178, t26, t177);
		}
		let t179 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t177, x6, x7, arg8);
		x48_0 = ld_u32((t179.as_ptr() as *const u8) as *const u8, t173, 8);
		x48_4 = ld_u32((t179.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t180 = cne_r(x43, t160);
		let t181 = x13 & t180;
		let t182 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t183 = t181 & t182;
		{
			let t184 = splat(x29);
			let t185 = t184 + x32;
			let t186 = t185 + x46_0;
			i06021d0416643402(l, lid0, t183, x5, t186, 0u32, x42);
			let t187 = splat(x29);
			let t188 = t187 + x32;
			let t189 = t188 + x46_0;
			i60a6117cd69cc18e(l, lid0, t183, x5, t189, x43);
		}
		let t190 = cne_r(x45, t26);
		if any(&t190) {
			let t191: *const u8;
			if ((x28) != (4294967295u32)) {
				let t192 = (bits(&t190).trailing_zeros() as usize).min(31);
				let t193 = words16(x3);
				t191 = { let j = t192; (((t193[32 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8) };
			} else {
				t191 = 0u64 as u64 as usize as *const u8;
			}
			let t194 = splat(x28);
			let t195 = t194 + x30;
			let t196 = t195 + x47_0;
			let t197 = x31 + x48_0;
			let t198 = ifee31252a6f6012c(l, lid0, t190, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t191, t196, x4, t197, x19);
		}
		x32 = x32 + x46_4;
		x30 = x30 + x47_4;
		x31 = x31 + x48_4;
		x41 = x41.wrapping_add(x7);
	}
	ibee3cd598e607d4b(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		let t199 = ceq_r(t56, t26);
		let t200 = live & t199;
		{
			let t201 = i37bd73fb32ab1aa1(l, lid0, t200, x4, x31);
		}
	}
}

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn iddb98302a82812b3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i729803cf1fbf4178(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `sk_cell`.
pub(super) unsafe fn iddba0acdbad5ec7f(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = t1 + t3;
	let t5 = splat(1u32);
	res = t4 - t5;
	return res;
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn ide6e7dada27e2e4e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i1ddf57e430045a42(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `state_live`.
pub(super) unsafe fn ided964054830ca5e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i288d9609b903dff8(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i3ab814a9fa019e6a(l, lid0, live, x0, x3);
		x4 = i052151a2b7a975b9(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any(&t5) { break; }
			let t7 = i3ab814a9fa019e6a(l, lid0, t5, x0, x5);
			let t8 = i3ea98e78b403d03a(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `phase_pstarts`.
pub(super) unsafe fn ie0030a961c9d36e2(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z8;
	let t1 = ceq_r(x2, t0);
	let t2 = live & !t1;
	let mut t3: R<8> = t1;
	if any(&t2) {
		let t4 = i7c331bfd1826ec35(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat(1u32);
		let t6 = x2 - t5;
		let t7 = i7c331bfd1826ec35(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t4, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let mut t9 = Z8;
	let t10 = live & t3;
	let t11 = live & !t3;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19 = t18 * x2;
	let t20 = t17 + t19;
	let t21: R<8> = lo(t20);
	let t22 = t15 + cat_w(t21, Z8);
	sta_u32(t22, live, t9);
}

/// `order_passes_items_n`.
pub(super) unsafe fn ie06fb9201616d5a8(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_92, mut x6_112, mut x6_120] = [Z8; 3];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i55fcc1d4b616d76b(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = ix_on(live, t1);
	let t5 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t4, 128);
	x6_120 = tst_r(t5, t5);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = Z8;
	let t10 = live & x6_120;
	let t11 = live & !x6_120;
	{
		let t12 = Z8;
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let t13: R<8>;
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let t15 = words16(x7);
			let t16 = words8(x6_112);
			let t17 = words8(x6_92);
			let mut t18 = [0u32; 32];
			let mut t19 = t14;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = splat(t16[j]);
				let t22 = splat(t17[j]);
				let t23 = ia844d1631f17b13c(l, lid0, splat(u32::MAX), t20, t21, t22);
				t18[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t13 = regs8(t18);
		} else {
			t13 = ia844d1631f17b13c(l, lid0, t11, x7, x6_112, x6_92);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `consolidate_passes_more`.
pub(super) unsafe fn ie085129e4fb6e3a7(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = id97c268fb67d6501(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `clif_rows_at`.
pub(super) unsafe fn ie0be9d22a516f109(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: u32) -> R<16> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [Z8; 2];
	let [mut x4, mut x8, mut x9] = [Z16; 3];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = Z8;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t0 = x4 + splat64(8u64);
	let t1 = x0 + t0;
	x7 = lda_u32(t1, live);
	let t2 = splat(x6);
	x8 = i2611d476ee2d1e54(l, lid0, live, x0, x4, t2);
	x9 = i4c99a37042755def(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `text_len`.
pub(super) unsafe fn ie0f958a38a2bd032(l: &Launch, lid0: u32, k: R<8>, x0: *const u8) -> R<8> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z8;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i03f4523147b2b9a4(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ie12fbb1174c4738f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i288d9609b903dff8(l, lid0, live, x0, x1, x2);
	let t1 = i3ab814a9fa019e6a(l, lid0, live, x0, t0);
	res = i113ad64cc8cfd91c(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `atoms_span`.
pub(super) unsafe fn ie2300e61e20da63e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> R<16> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	x3 = t2 + splat64(x1 as u64);
	let t3 = x3 & splat64(!(x2.wrapping_sub(1u32) as u64));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 16);
	let t6 = t5 + x3;
	let t7 = lda_u32(t6, live);
	let t8 = sx64(t7);
	let t9 = t8 * splat64((x2 as i64) as u64);
	res = t3 + t9;
	return res;
}

/// `sk_label_grow`.
pub(super) unsafe fn ie236cdb1b11211de(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x1, mut x9] = [Z8; 2];
	let [mut x4, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = x0 + splat64(56u64);
	let t3 = lda_u64(t2, live);
	let t4: R<8> = lo(t3);
	let t5 = splat(1u32);
	let t6 = t4 + t5;
	let t7 = splat(2u32);
	let t8 = t7 * t6;
	let t9 = cle_r(t8, x1);
	let t10 = splat(2048u32);
	let t11 = cge_r(x1, t10);
	let t12 = t9 | t11;
	let t13 = t12 & live;
	if any(&t13) {
		return;
	}
	x2 = 0u32;
	loop {
		let t14 = splat(x2);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if !any(&t16) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			let t17 = x0 + splat64(18768u64);
			let t18 = t17 + splat64((x2 as u64).wrapping_mul(16u64));
			let t19 = t18 + splat64((x3 as u64).wrapping_mul(8u64));
			x4 = lda_u64(t19, live);
			let t20: R<8> = lo(x4);
			let t21 = x0 + splat64(51536u64);
			let t22 = t21 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64));
			sta_u32(t22, live, t20);
			let t23 = shr64(x4, 32u64 as u32);
			let t24: R<8> = lo(t23);
			let t25 = x0 + splat64(51536u64);
			let t26 = t25 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64));
			sta_u32(t26, live, t24);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t29 = t7 * x1;
	let t30 = x0 + splat64(48u64);
	let t31 = cat_w(lo(t29), Z8);
	sta_u64(t30, live, t31);
	x5 = 0u32;
	loop {
		let t32 = t7 * x1;
		let t33 = splat(x5);
		let t34 = clt_r(t33, t32);
		let t35 = t34 & live;
		if !any(&t35) { break; }
		let t36 = x0 + splat64(18768u64);
		let t37 = t36 + splat64((x5 as u64).wrapping_mul(16u64));
		let t38 = t37 + splat64(0u64.wrapping_mul(8u64));
		let t39 = splat64((-1i64) as u64);
		sta_u64(t38, live, t39);
		let t40 = x0 + splat64(18768u64);
		let t41 = t40 + splat64((x5 as u64).wrapping_mul(16u64));
		let t42 = t41 + splat64(1u64.wrapping_mul(8u64));
		let t43 = splat64(0i64 as u64);
		sta_u64(t42, live, t43);
		let t44 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t45 = x0 + splat64(56u64);
	let t46 = splat64(0u64);
	sta_u64(t45, live, t46);
	x6 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x6);
		let t49 = clt_r(t48, x1);
		t47 = t47 & t49;
		if !any(&t47) { break; }
		let mut t50 = Z8;
		let t51 = x0 + splat64(51536u64);
		let t52 = t51 + splat64((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64));
		let t53 = lda_u32(t52, t47);
		let t54 = x0 + splat64(51536u64);
		let t55 = t54 + splat64((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64));
		let t56 = lda_u32(t55, t47);
		let t57: R<8> = lo(t56);
		let t58 = shl64(cat_w(t57, Z8), 32u64 as u32);
		let t59: R<8> = lo(t53);
		x7 = cat_w(t59, Z8) | t58;
		let t60 = x0 + splat64(51536u64);
		let t61 = t60 + splat64((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64));
		let t62 = lda_u32(t61, t47);
		let t63 = x0 + splat64(51536u64);
		let t64 = t63 + splat64((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64));
		let t65 = lda_u32(t64, t47);
		let t66: R<8> = lo(t65);
		let t67 = shl64(cat_w(t66, Z8), 32u64 as u32);
		let t68: R<8> = lo(t62);
		x8 = cat_w(t68, Z8) | t67;
		let t69 = eq64(x7, splat64((-1i64) as u64));
		let t70 = t69 & t47;
		if any(&t70) {
			t50 = t50 | t47;
		}
		let t71: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t50[r])));
		if any(&t71) {
			x9 = i2949c9afe1bb9537(l, lid0, t47, x0, x7);
			let t72 = x0 + splat64(18768u64);
			let t73: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t74: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t75 = cat_w(t73, t74);
			let t76 = t72 + t75;
			let t77 = t76 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t77, t47, x7);
			let t78 = x0 + splat64(18768u64);
			let t79: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t80: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t81 = cat_w(t79, t80);
			let t82 = t78 + t81;
			let t83 = t82 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t83, t47, x8);
			let t84 = x0 + splat64(56u64);
			let t85 = lda_u64(t84, t47);
			let t86 = t85;
			let t87 = t85 + splat64(1u64);
			sta_u64(t84, t47, t87);
		}
		let t88 = t47 & live;
		let t89 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn ie2bf8020e1cdb9cb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i87ea16f4e96fb778(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `state_layers`.
pub(super) unsafe fn ie35f9f25b562ff7b(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4 = Z8;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = splat(x1);
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x4, t0);
		let t2 = splat(if x3 < 65u32 { u32::MAX } else { 0 });
		let t3 = t1 & t2;
		if !any(&t3) { break; }
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
		let t5 = splat64(arg0 as usize as u64);
		let t6 = id5833010f269c4c7(l, lid0, splat(u32::MAX), t5, x4);
		for j in 0..32 { { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (x2b.wrapping_add((t4 as u64).wrapping_mul(64u64) as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(4160)) as *mut u8, 64); } }
		let t7 = iota(x2i);
		x4 = ld_u32(x2b.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(64u64) as usize).wrapping_add(40u64 as usize) as *const u8, t7, 4160);
	}
	res = x3;
	return res;
}

/// `k0_pass_keep_inner`.
pub(super) unsafe fn ie3d50274f9679faf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z8; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [Z16; 4];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<8> = t6;
	if any(&t7) {
		let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		let t14 = x10 + splat64(320u64);
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ne64(t16, splat64(18446744073709551615u64));
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = splat64(arg0 as usize as u64);
			let t20 = splat((arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = id82e3f7ba45cd0d0(l, lid0, live, t19, t20);
			let t21 = addrs_w(x11, live);
			let t22 = splat64(arg0 as usize as u64);
			let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = id82e3f7ba45cd0d0(l, lid0, live, t22, t23);
			let t24 = addrs_w(x12, live);
			x13 = 0u32;
			let mut t25 = live;
			loop {
				let t26 = ied47ec8e8577e8b9(l, lid0, t25, x12);
				let t27 = splat(x13);
				let t28 = clt_r(t27, t26);
				t25 = t25 & t28;
				if !any(&t25) { break; }
				let mut t29 = Z8;
				let t30 = splat(x13);
				let t31 = ia0d700dcf43897d7(l, lid0, t25, x12, t30);
				let t32: R<8> = lo(t31);
				x14 = i6bf253ec6ebf54c4(l, lid0, t25, x11, t32);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x14, t33);
				let t35 = t25 & t34;
				if any(&t35) {
					t29 = t29 | t35;
				}
				let t36: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t29[r])));
				if any(&t36) {
					let t37: R<8> = lo(x14);
					let t38 = x11 + cat_w(t37, Z8);
					sta_u32(t38, t36, t33);
					let t39 = x11 + splat64(376u64);
					let t40: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
					let t42: R<8> = lo(t41);
					let t43 = splat(8u32);
					let t44 = x14 + t43;
					let t45: R<8> = lo(t44);
					let t46 = x11 + cat_w(t45, Z8);
					sta_u32(t46, t36, t42);
					let t47 = x11 + splat64(376u64);
					let t48: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t49 = cat_w(lo(x14), Z8);
					sta_u64(t47, t36, t49);
				}
				let t50 = t25 & live;
				let t51 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t52 = live;
			loop {
				let t53 = splat(if x15 < 8u32 { u32::MAX } else { 0 });
				t52 = t52 & t53;
				if !any(&t52) { break; }
				let t54 = x10 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64);
				let t55: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64) as u64 as usize));
				let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
				let t57 = splat(4294967295u32);
				let t58 = ceq_r(t56, t57);
				let t59 = t52 & t58;
				{
					live = live & !t59;
				}
				let t60 = t52 & live;
				let t61 = x15;
				x15 = x15.wrapping_add(1u32);
				t52 = t52 & live;
			}
			if any(&live) {
				x16 = ib831eafee33f462d(l, lid0, live, arg0, arg2);
				let t62 = addrs_w(x16, live);
				x17 = i5666b9a2c516bdc8(l, lid0, live, x16);
				x18 = i59e26fd0a64bf471(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t63 = live;
				loop {
					let t64 = splat(x20);
					let t65 = clt_r(t64, x17);
					t63 = t63 & t65;
					if !any(&t63) { break; }
					let t66 = x10 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
					let t67: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
					x21 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
					let t68 = splat(x20);
					let t69 = i7ef0feefc5d3b337(l, lid0, t63, x16, t68);
					x22 = lo(t69);
					x23 = 64u32;
					x24 = i6bf253ec6ebf54c4(l, lid0, t63, x11, x22);
					let t70 = x11 + splat64(376u64);
					let t71: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
					x25 = lo(t72);
					let t73 = splat(4294967295u32);
					let t74 = cne_r(x24, t73);
					let t75 = splat(24u32);
					let t76 = x24 + t75;
					let t77: R<8> = lo(t76);
					let t78 = x11 + cat_w(t77, Z8);
					let t79 = lda_u32(t78, t63);
					let t80 = splat(8u32);
					let t81 = cne_r(t79, t80);
					let t82 = t74 & t81;
					let t83 = t63 & t82;
					{
						x24 = bsl_r(t83, t73, x24);
					}
					let t84 = ceq_r(x24, t73);
					let t85 = cne_r(x25, t0);
					let t86 = t84 & t85;
					let t87 = x25 + t75;
					let t88: R<8> = lo(t87);
					let t89 = x11 + cat_w(t88, Z8);
					let t90 = lda_u32(t89, t63);
					let t91 = ceq_r(t90, t80);
					let t92 = t86 & t91;
					let mut t93 = Z8;
					let t94 = t63 & t92;
					let t95 = t63 & !t92;
					{
						t93 = bsl_r(t94, x25, t93);
					}
					{
						t93 = bsl_r(t95, t73, t93);
					}
					x26 = t93;
					let t96 = cne_r(x24, t73);
					let mut t97 = Z8;
					let t98 = t63 & t96;
					let t99 = t63 & !t96;
					{
						t97 = bsl_r(t98, t0, t97);
					}
					if any(&t99) {
						let t100 = i9bdc1edb2a5f7dd7(l, lid0, t99, x11);
						let t101 = cne_r(x26, t73);
						let mut t102 = Z8;
						let t103 = t99 & t101;
						let t104 = t99 & !t101;
						{
							t102 = bsl_r(t103, t0, t102);
						}
						{
							let t105 = splat(x23);
							t102 = bsl_r(t104, t105, t102);
						}
						let t106 = t100 + t102;
						t97 = bsl_r(t99, t106, t97);
					}
					x27 = t97;
					let t107 = cgt_r(x27, t0);
					let t108 = t63 & t107;
					let mut t109: R<8> = t107;
					if any(&t108) {
						let t110 = x11 + splat64(352u64);
						let t111: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
						let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
						let t113: R<8> = lo(t112);
						let t114 = splat(384u32);
						let t115 = t114 + t113;
						let t116 = t115 + x27;
						let t117 = cat_w(lo(t116), Z8);
						let t118 = i8f193d3a8e64f642(l, lid0, t108, arg5, 12u32, t117);
						let t119 = !t118;
						t109 = bsl_r(t108, t119, t109);
					}
					let t120 = t63 & t109;
					{
						live = live & !t120;
					}
					let t121 = t63 & live;
					if any(&t121) {
						let t122 = ceq_r(x24, t73);
						let t123 = t121 & t122;
						{
							i557948453b9eba55(l, lid0, t123, x11);
						}
						let t124 = cne_r(x26, t73);
						let t125 = t121 & t124;
						{
							let t126 = x26 + t80;
							let t127: R<8> = lo(t126);
							let t128 = x11 + cat_w(t127, Z8);
							let t129 = lda_u32(t128, t125);
							let t130 = x11 + splat64(376u64);
							let t131: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
							let t132 = cat_w(lo(t129), Z8);
							sta_u64(t130, t125, t132);
						}
						let t133 = ceq_r(x24, t73);
						let t134 = ceq_r(x26, t73);
						x28 = t133 & t134;
						let t135 = cne_r(x24, t73);
						let mut t136 = Z8;
						let t137 = t121 & t135;
						let t138 = t121 & !t135;
						{
							t136 = bsl_r(t137, x24, t136);
						}
						{
							let t139 = cne_r(x26, t73);
							let mut t140 = Z8;
							let t141 = t138 & t139;
							let t142 = t138 & !t139;
							{
								t140 = bsl_r(t141, x26, t140);
							}
							{
								let t143 = x11 + splat64(352u64);
								let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
								let t145 = ldj_u64(|j| (t144[j] as *const u8) as *const u8);
								let t146: R<8> = lo(t145);
								let t147 = splat(384u32);
								let t148 = t147 + t146;
								t140 = bsl_r(t142, t148, t140);
							}
							t136 = bsl_r(t138, t140, t136);
						}
						x29 = t136;
						let t149 = splat(4u32);
						let t150 = x29 + t149;
						let t151: R<8> = lo(t150);
						let t152 = x11 + cat_w(t151, Z8);
						sta_u32(t152, t121, t0);
						x30 = 0u32;
						loop {
							if !(x30 < 4u32) { break; }
							let t153: R<8> = lo(x29);
							let t154 = x11 + cat_w(t153, Z8);
							let t155 = t154 + splat64(8u64);
							let t156 = t155 + splat64(2u32.wrapping_mul(x30) as u64);
							let t157 = splat(0u16 as u32);
							sta_u16(t156, t121, t157);
							let t158 = x30;
							x30 = x30.wrapping_add(1u32);
						}
						let t159 = x29 + t75;
						let t160: R<8> = lo(t159);
						let t161 = x11 + cat_w(t160, Z8);
						sta_u32(t161, t121, t80);
						let t162 = splat(28u32);
						let t163 = x29 + t162;
						let t164: R<8> = lo(t163);
						let t165 = x11 + cat_w(t164, Z8);
						sta_u32(t165, t121, t0);
						x31 = 0u32;
						loop {
							if !(x31 < 8u32) { break; }
							let t166 = x19 + x21;
							let t167 = idb3c8722a4eaf2f9(l, lid0, t121, x10, x17, x18, t166, x31);
							let t168 = idb3c8722a4eaf2f9(l, lid0, t121, x10, x17, x18, x19, x31);
							let t169 = t167 - t168;
							let t170 = x29 + t2;
							let t171 = splat(4u32.wrapping_mul(x31));
							let t172 = t170 + t171;
							let t173: R<8> = lo(t172);
							let t174 = x11 + cat_w(t173, Z8);
							sta_u32(t174, t121, t169);
							let t175 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let t176: R<8> = lo(x29);
						let t177 = x11 + cat_w(t176, Z8);
						sta_u32(t177, t121, x22);
						let t178 = t121 & x28;
						{
							let t179 = splat(x23);
							let t180 = x29 + t179;
							let t181 = splat(384u32);
							let t182 = t180 - t181;
							let t183 = x11 + splat64(352u64);
							let t184: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
							let t185 = cat_w(lo(t182), Z8);
							sta_u64(t183, t178, t185);
						}
						let t186 = ceq_r(x24, t73);
						let t187 = t121 & t186;
						{
							i7523879db9252f41(l, lid0, t187, x11, x29);
						}
						x19 = x19 + x21;
					}
					let t188 = t63 & live;
					let t189 = x20;
					x20 = x20.wrapping_add(1u32);
					t63 = t63 & live;
				}
			}
		}
	}
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn ie3ecdf83eec4edc9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = t33 + splat64(20u64);
		let t35 = lda_u32(t34, live);
		let t36 = clt_r(x9, t35);
		let t37 = live & t36;
		if any(&t37) {
			i6a8b517df4245125(l, lid0, t37, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t38 = i52a33c8f4bf24118(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = live & t39;
		if any(&t40) {
			let t41 = ix_on(t40, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t40, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = i03dff7decfc8a3fc(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t46 = i52a33c8f4bf24118(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t47 = i1b24f01f846e490d(l, lid0, t40, t45.as_ptr() as *const u8, 0u32, t46, x9);
			let t48 = splat(4u32);
			let t49 = t48 * t47;
			let t50 = t44 + t49;
			let t51: R<8> = lo(t50);
			let t52 = t42 + cat_w(t51, Z8);
			sta_u32(t52, t40, x9);
		}
		let t53 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t57 = t55 * t56;
		let t58 = clt_r(x9, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ix_on(t59, t14);
			let t61 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t60, 40);
			let t62 = ix_on(t59, t14);
			let t63 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t62, 40);
			let t64 = i208733703cf6c2c5(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			let t65 = id1f5f874e7209430(l, lid0, t59, t31.as_ptr() as *const u8, 0u32, t64.as_ptr() as *const u8, 0u32);
			let t66 = if446495c980f9979(l, lid0, t59, t10.as_ptr() as *const u8, 0u32);
			let t67 = ix_on(t59, t14);
			let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
			let t69 = if641a39680684fdd(l, lid0, t59, t17.as_ptr() as *const u8, 0u32);
			let t70 = t68 * t69;
			let t71 = i18f399acaa65fbfc(l, lid0, t59, t65.as_ptr() as *const u8, 0u32, t70, x9);
			let t72 = splat(4u32);
			let t73 = t72 * t71;
			let t74 = t63 + t73;
			let t75: R<8> = lo(t74);
			let t76 = t61 + cat_w(t75, Z8);
			sta_u32(t76, t59, x9);
		}
	}
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn ie470f66fecb60874(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i1ea98e98ed24dfbd(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u64, x0);
	return res;
}

/// `sk_clear`.
pub(super) unsafe fn ie4ca7f581dc0d771(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	sta_u64(x0, live, t0);
	let t1 = x0 + splat64(8u64);
	sta_u64(t1, live, t0);
	let t2 = x0 + splat64(16u64);
	sta_u64(t2, live, t0);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t3 = x0 + splat64(80u64);
		let t4 = t3 + splat64(x1 as u64);
		let t5 = splat(0u8 as u32);
		sta_u8(t4, live, t5);
		let t6 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		let t7 = x0 + splat64(336u64);
		let t8 = t7 + splat64((x2 as u64).wrapping_mul(4u64));
		let t9 = splat(0i32 as u32);
		sta_u32(t8, live, t9);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `r64`.
#[inline]
pub(super) unsafe fn ie4f5d4d282b5e53d(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ie530d78a08188aed(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i2b3c891a1ebf2e24(l, lid0, live, x0, x1, x2);
	let t1 = i1fea676fe4aa6359(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `rel_claim_rows`.
pub(super) unsafe fn ie56a721805a039a4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg5: *const u8, x2: u32, x3: R<8>, x4: R<8>) -> R<8> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z8; 9];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = x3 + t0;
	let t1 = splat(8u32);
	let t2 = x5 + t1;
	let t3: R<8> = lo(t2);
	let t4 = x0 + cat_w(t3, Z8);
	x6 = lda_u32(t4, live);
	let t5 = splat(20u32);
	let t6 = x5 + t5;
	let t7: R<8> = lo(t6);
	let t8 = x0 + cat_w(t7, Z8);
	x7 = lda_u32(t8, live);
	let t9 = splat(24u32);
	let t10 = x5 + t9;
	x8 = iffbd4ad78b670a46(l, lid0, live, x0, t10, 8u32);
	let t11 = splat(12u32);
	let t12 = x5 + t11;
	let t13: R<8> = lo(t12);
	let t14 = x0 + cat_w(t13, Z8);
	x9 = lda_u32(t14, live);
	let mut t15 = live;
	loop {
		let t16 = i6264140b23e21dc8(l, lid0, t15, x9, x6);
		let t17: R<8> = lo(x4);
		let t18 = lt64(t16, cat_w(t17, Z8));
		t15 = t15 & t18;
		if !any(&t15) { break; }
		let t19 = i3538d1813139b185(l, lid0, t15, x9, x6);
		x10 = lo(t19);
		x11 = 0u32;
		let mut t20 = t15;
		loop {
			let t21 = splat(x11);
			let t22 = clt_r(t21, x7);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = splat(x11.wrapping_mul(776u32));
			x12 = x8 + t23;
			let t24 = Z8;
			let t25 = x12 + t24;
			let t26: R<8> = lo(t25);
			let t27 = x0 + cat_w(t26, Z8);
			let t28 = lda_u32(t27, t20);
			x13 = x10 * t28;
			let t29 = splat(16384u32);
			let t30 = cge_r(x13, t29);
			let mut t31 = Z8;
			let t32 = t20 & t30;
			let t33 = t20 & !t30;
			{
				t31 = bsl_r(t32, t29, t31);
			}
			{
				let t34 = splat(64u32);
				t31 = bsl_r(t33, t34, t31);
			}
			x14 = i2eae0f7f2024913d(l, lid0, t20, arg5, x2, x13, t31);
			let t35 = splat(4294967295u32);
			let t36 = ceq_r(x14, t35);
			let t37 = t20 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t20 & live;
			if any(&t39) {
				let t40: R<8> = lo(x14);
				let t41: R<8> = lo(x12);
				let t42 = cat_w(t40, Z8) - cat_w(t41, Z8);
				let t43 = x12 + t1;
				let t44 = t1 * x9;
				let t45 = t43 + t44;
				let t46: R<8> = lo(t45);
				let t47 = x0 + cat_w(t46, Z8);
				sta_u64(t47, t39, t42);
			}
			let t48 = t20 & live;
			let t49 = x11;
			x11 = x11.wrapping_add(1u32);
			t20 = t20 & live;
		}
		let t50 = t15 & live;
		if any(&t50) {
			let t51 = splat(1u32);
			let t52 = x9 + t51;
			let t53 = x5 + t11;
			let t54: R<8> = lo(t53);
			let t55 = x0 + cat_w(t54, Z8);
			sta_u32(t55, t50, t52);
			let t56 = x9 + t51;
			let t57 = i6264140b23e21dc8(l, lid0, t50, t56, x6);
			let t58: R<8> = lo(t57);
			let t59 = splat(4u32);
			let t60 = x5 + t59;
			let t61: R<8> = lo(t60);
			let t62 = x0 + cat_w(t61, Z8);
			sta_u32(t62, t50, t58);
		}
		let t63 = t15 & live;
		let t64 = splat(1u32);
		let t65 = x9 + t64;
		let t66 = x9;
		x9 = t65;
		t15 = t15 & live;
	}
	if any(&live) {
		let t67 = Z8;
		let t68 = x5 + t67;
		let t69: R<8> = lo(t68);
		let t70 = x0 + cat_w(t69, Z8);
		let t71 = lda_u32(t70, live);
		let t72 = t71 + x4;
		sta_u32(t70, live, t72);
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = live & !live;
	}
	res
}

/// `src_of`.
pub(super) unsafe fn ie5864b40441d90c9(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z8; 2];
	let [mut x4_8, mut x4_16] = [Z16; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = id82e3f7ba45cd0d0(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = x4_8 + splat64(344u64);
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i112ab5d1cad8a56e(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 32];
		let t7 = words16(x4_8);
		let t8 = words16(x4_16);
		let t9 = words8(x4_36);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(arg0 as usize as u64);
	let t12 = splat(x5_0);
	let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64(424u64);
	let t14 = addrs_w(x4_16, live);
	x4_36 = Z8;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = i3ab814a9fa019e6a(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = ic464e8e9a76a3c88(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 32];
	let t28 = words16(x4_8);
	let t29 = words16(x4_16);
	let t30 = words8(x4_36);
	for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[32 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..32 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ie5b13a7fdd4a6bc4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i184eaab9f5501838(l, lid0, live, x0, x1, x2);
	let t1 = i3ab814a9fa019e6a(l, lid0, live, x0, t0);
	res = i113ad64cc8cfd91c(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn ie5dee252c92ce003(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = x0 + x1;
	return res;
}

