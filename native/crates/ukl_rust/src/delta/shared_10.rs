//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn ia765e5d483b0221b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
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
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !any(&t15) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47 = i12a40eee111ae7c8(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 32);
		x6 = i12732fbfe8186825(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 32);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 32);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 32);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 32);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 32);
				x7 = i12a40eee111ae7c8(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 32);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i12732fbfe8186825(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i12732fbfe8186825(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `consolidate_count_inner`.
#[inline(never)]
pub(super) unsafe fn ia76c710e031a7ca2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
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
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = idf3d83862567450d(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = ia80f21088587b443(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t23, t24);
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
		let t49 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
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
		let t54 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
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

/// `ukl_tg_sum`.
#[inline(never)]
pub(super) unsafe fn ia79d546f711e5d39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i3d3438d06e30b9e2(l, lid0, live, x0);
		return res;
	}
	x7 = i3d3438d06e30b9e2(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words8(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(32u32);
				}
				let mut t8 = words8(x8);
				t8[j] = x8_j as u32;
				x8 = regs8(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = and_r(t4, t11);
		if !any(&t4) { break; }
		let mut t12: [uint32x4_t; 8];
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = [vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4)), vld1q_u32(t13.add(8)), vld1q_u32(t13.add(12)), vld1q_u32(t13.add(16)), vld1q_u32(t13.add(20)), vld1q_u32(t13.add(24)), vld1q_u32(t13.add(28))];
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = [Z; 8];
			let t17 = words8(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = add_r(x8, t12);
		x8 = bsl_r(t4, t18, x8);
		let t19 = and_r(t4, live);
		x9 = x9.wrapping_add(32u32);
	}
	x10 = i3d3438d06e30b9e2(l, lid0, live, x8);
	i5fd0095a33e0e8fd(l, lid0, live);
	res = x10;
	return res;
}

/// `merge_places_items_n`.
#[inline(never)]
pub(super) unsafe fn ia7e955e2dd4d9c95(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i8f5c2dc3a8947b95(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i700a268a2eaa4296(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = mul_r(t19, t20);
		let t22 = i2c2ad28c3ac66fa3(l, lid0, t14, t16, t21);
		let t23 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i3c228683969ddddb(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = add_r(t28, t29);
		let t31 = mul_r(t25, t30);
		let t32: [uint32x4_t; 8];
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
				let t40 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = i2c2ad28c3ac66fa3(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_start`.
#[inline(never)]
pub(super) unsafe fn ia800fe4fb18a56c6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = icebb7430d30f319c(l, lid0, live, x0, x1, x2);
	let t1 = add64(x1, splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, t2);
	return res;
}

/// `k0_walk`.
#[inline(never)]
pub(super) unsafe fn ia8067c99828c18c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t0 = iac67238e39bcd2b6(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
			t4 = and_r(t4, live);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = and_r(t4, t6);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = [Z; 8];
		x6 = t8;
		x7 = ibe720e3942131a1c(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = and_r(t9, t10);
			if !any(&t9) { break; }
			let t11 = i0fce76914efbaff6(l, lid0, t9, &mut (*x0), x7);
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
			x7 = i637701ddcd8f5bb7(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = bic_r(live, t24);
				t24 = and_r(t24, live);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = and_r(t24, t26);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = i5f15ef987445f3b3(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = and_r(live, t28);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = bic_r(live, t30);
					t30 = and_r(t30, live);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = and_r(t30, t32);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = i5f15ef987445f3b3(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = and_r(live, t34);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = bic_r(live, t36);
						t36 = and_r(t36, live);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = and_r(t36, t38);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = ie5a7eff1d31cc571(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = and_r(t39, t40);
						{
							res = bsl_r(t41, x9, res);
							live = bic_r(live, t41);
						}
						t39 = and_r(t39, live);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = and_r(t39, t42);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words8(live);
							for j in 0..32 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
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
							let t52 = add64(splat64((x10.as_mut_ptr() as *const u8) as usize as u64), t51);
							let t53 = cat_w(lo(t52), hi(t52));
							i7699cd3d2b62b791(l, lid0, live, x1b, x1i, 0u32, t53);
							if !(0i32 != 0) { break; }
						}
						x11 = i5f15ef987445f3b3(l, lid0, live, &mut (*x0), x5, 30u32);
						let t54 = cne_r(x11, t7);
						let t55 = and_r(live, t54);
						if any(&t55) {
							let mut t56 = t55;
							loop {
								let t57 = splat64(((-1i32) as i64) as u64);
								x12 = id79842bb5b54ae2b(l, lid0, t56, &mut (*x0), x1b, x1i, x2, t57, x11, &mut (*x3));
								let t58 = cne_r(x12, t7);
								let t59 = and_r(t56, t58);
								{
									res = bsl_r(t59, x12, res);
									live = bic_r(live, t59);
								}
								t56 = and_r(t56, live);
								if any(&t56) {
									let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t56 = and_r(t56, t60);
								}
								if !any(&t56) { break; }
							}
						}
						if any(&live) {
							x13 = i5f15ef987445f3b3(l, lid0, live, &mut (*x0), x2, 27u32);
							let t61 = ceq_r(x13, t7);
							let t62 = and_r(live, t61);
							{
								res = bsl_r(t62, t7, res);
								live = bic_r(live, t62);
							}
							if any(&live) {
								let t63 = iac67238e39bcd2b6(l, lid0, live, &mut (*x0), x13);
								let t64 = splat(23u32);
								let t65 = cne_r(t63, t64);
								let t66 = and_r(live, t65);
								if any(&t66) {
									let mut t67 = t66;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t67, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t68 = splat(8u32);
										res = bsl_r(t67, t68, res);
										live = bic_r(live, t67);
										t67 = and_r(t67, live);
										if any(&t67) {
											let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t67 = and_r(t67, t69);
										}
										if !any(&t67) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = ibe720e3942131a1c(l, lid0, live, &mut (*x0), x13);
									let mut t70 = live;
									loop {
										let t71 = cne_r(x15, t7);
										t70 = and_r(t70, t71);
										if !any(&t70) { break; }
										let mut t72 = [Z; 8];
										let t73 = if796d984b7136726(l, lid0, t70, &mut (*x0), x15);
										let t74 = mvn_r(t73);
										let t75 = and_r(t70, t74);
										if any(&t75) {
											t72 = orr_r(t72, t75);
										}
										let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t72[r]));
										if any(&t76) {
											x16 = iac67238e39bcd2b6(l, lid0, t76, &mut (*x0), x15);
											let t77 = splat(25u32);
											let t78 = ceq_r(x16, t77);
											let t79 = and_r(t76, t78);
											if any(&t79) {
												let mut t80 = t79;
												loop {
													let t81 = (*x0)[22];
													x17 = iff89897d2c1e6711(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x14, t81, x15, &mut (*x3));
													let t82 = cne_r(x17, t7);
													let t83 = and_r(t80, t82);
													{
														res = bsl_r(t83, x17, res);
														live = bic_r(live, t83);
													}
													t80 = and_r(t80, live);
													if any(&t80) {
														let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t80 = and_r(t80, t84);
													}
													if !any(&t80) { break; }
												}
											}
											let t85 = bic_r(t76, t78);
											if any(&t85) {
												let t86 = splat(26u32);
												let t87 = ceq_r(x16, t86);
												let t88 = and_r(t85, t87);
												if any(&t88) {
													x18 = i5f15ef987445f3b3(l, lid0, t88, &mut (*x0), x15, 33u32);
													let t89 = ceq_r(x18, t7);
													let t90 = and_r(t88, t89);
													if any(&t90) {
														let mut t91 = t90;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t91, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t92 = splat(9u32);
															res = bsl_r(t91, t92, res);
															live = bic_r(live, t91);
															t91 = and_r(t91, live);
															if any(&t91) {
																let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t91 = and_r(t91, t93);
															}
															if !any(&t91) { break; }
														}
													}
													let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t72[r]));
													if any(&t94) {
														let t95 = iac67238e39bcd2b6(l, lid0, t94, &mut (*x0), x18);
														let t96 = cne_r(t95, t77);
														let t97 = and_r(t94, t96);
														if any(&t97) {
															let mut t98 = t97;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t99 = splat(10u32);
																res = bsl_r(t98, t99, res);
																live = bic_r(live, t98);
																t98 = and_r(t98, live);
																if any(&t98) {
																	let t100 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = and_r(t98, t100);
																}
																if !any(&t98) { break; }
															}
														}
														let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t72[r]));
														if any(&t101) {
															let mut t102 = t101;
															loop {
																let t103 = (*x0)[23];
																x19 = iff89897d2c1e6711(l, lid0, t102, &mut (*x0), x1b, x1i, x2, x14, t103, x18, &mut (*x3));
																let t104 = cne_r(x19, t7);
																let t105 = and_r(t102, t104);
																{
																	res = bsl_r(t105, x19, res);
																	live = bic_r(live, t105);
																}
																t102 = and_r(t102, live);
																if any(&t102) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t102 = and_r(t102, t106);
																}
																if !any(&t102) { break; }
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
														x20 = i5f15ef987445f3b3(l, lid0, t110, &mut (*x0), x15, 35u32);
														let t111 = ceq_r(x20, t7);
														let t112 = and_r(t110, t111);
														if any(&t112) {
															let mut t113 = t112;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t114 = splat(11u32);
																res = bsl_r(t113, t114, res);
																live = bic_r(live, t113);
																t113 = and_r(t113, live);
																if any(&t113) {
																	let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t113 = and_r(t113, t115);
																}
																if !any(&t113) { break; }
															}
														}
														let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t72[r]));
														if any(&t116) {
															loop {
																let t117 = words8(t116);
																for j in 0..32 { if t117[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t118 = iota(0u32);
																let t119 = words8(t118);
																stj_u64(t116, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t119[j] as usize * 48));
																let t120 = cat_w(lo(x2), [Z; 8]);
																let t121 = words8(t118);
																stj_u64(t116, t120, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t121[j] as usize * 48));
																let t122 = words8(t118);
																stj_u64(t116, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t122[j] as usize * 48));
																let t123 = splat64(((-1i32) as i64) as u64);
																let t124 = words8(t118);
																stj_u64(t116, t123, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t124[j] as usize * 48));
																let t125 = words8(t118);
																stj_u64(t116, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t125[j] as usize * 48));
																let t126 = i530d8a85a5625b49(l, lid0, t116, &mut (*x0), x20);
																let t127 = words8(t118);
																stj_u64(t116, t126, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t127[j] as usize * 48));
																let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t118[r], vdupq_n_u32(48)));
																let t129: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t118[r], vdupq_n_u32(48)));
																let t130 = cat_w(lo(t128), lo(t129));
																let t131 = add64(splat64((x21.as_mut_ptr() as *const u8) as usize as u64), t130);
																let t132 = cat_w(lo(t131), hi(t131));
																i7699cd3d2b62b791(l, lid0, t116, x1b, x1i, 1u32, t132);
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t133 = t116;
															loop {
																let t134 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t133 = and_r(t133, t134);
																if !any(&t133) { break; }
																let t135: u32;
																if ((x22) == (0u32)) {
																	t135 = 34u32;
																} else {
																	t135 = 36u32;
																}
																x23 = i5f15ef987445f3b3(l, lid0, t133, &mut (*x0), x15, t135);
																let t136 = ceq_r(x23, t7);
																let t137 = and_r(t133, t136);
																if any(&t137) {
																	let mut t138 = t137;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t138, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t139 = splat(12u32);
																		res = bsl_r(t138, t139, res);
																		live = bic_r(live, t138);
																		t138 = and_r(t138, live);
																		if any(&t138) {
																			let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t138 = and_r(t138, t140);
																		}
																		if !any(&t138) { break; }
																	}
																}
																let t141 = and_r(t133, live);
																if any(&t141) {
																	loop {
																		let t142 = words8(t141);
																		for j in 0..32 { if t142[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t143 = iota(0u32);
																		let t144 = words8(t143);
																		stj_u64(t141, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t144[j] as usize * 48));
																		let t145 = cat_w(lo(x2), [Z; 8]);
																		let t146 = words8(t143);
																		stj_u64(t141, t145, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t146[j] as usize * 48));
																		let t147 = words8(t143);
																		stj_u64(t141, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t147[j] as usize * 48));
																		let t148 = splat64(((-1i32) as i64) as u64);
																		let t149 = words8(t143);
																		stj_u64(t141, t148, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t149[j] as usize * 48));
																		let t150 = splat64((x22 as i64) as u64);
																		let t151 = words8(t143);
																		stj_u64(t141, t150, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t151[j] as usize * 48));
																		let t152 = cat_w(lo(x23), [Z; 8]);
																		let t153 = words8(t143);
																		stj_u64(t141, t152, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t153[j] as usize * 48));
																		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(48)));
																		let t155: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(48)));
																		let t156 = cat_w(lo(t154), lo(t155));
																		let t157 = add64(splat64((x24.as_mut_ptr() as *const u8) as usize as u64), t156);
																		let t158 = cat_w(lo(t157), hi(t157));
																		i7699cd3d2b62b791(l, lid0, t141, x1b, x1i, 2u32, t158);
																		if !(0i32 != 0) { break; }
																	}
																	let mut t159 = t141;
																	loop {
																		x25 = i97c5d8d15b5322e1(l, lid0, t159, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t160 = cne_r(x25, t7);
																		let t161 = and_r(t159, t160);
																		{
																			res = bsl_r(t161, x25, res);
																			live = bic_r(live, t161);
																		}
																		t159 = and_r(t159, live);
																		if any(&t159) {
																			let t162 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t159 = and_r(t159, t162);
																		}
																		if !any(&t159) { break; }
																	}
																}
																let t163 = and_r(t133, live);
																let t164 = x22;
																x22 = x22.wrapping_add(1u32);
																t133 = and_r(t133, live);
															}
														}
													}
													let t165 = bic_r(t107, t109);
													if any(&t165) {
														let mut t166 = t165;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t166, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t167 = splat(13u32);
															res = bsl_r(t166, t167, res);
															live = bic_r(live, t166);
															t166 = and_r(t166, live);
															if any(&t166) {
																let t168 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t166 = and_r(t166, t168);
															}
															if !any(&t166) { break; }
														}
													}
												}
											}
											let t169: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t72[r]));
											if any(&t169) {
												let t170 = add64(x14, splat64(1i64 as u64));
												let t171 = x14;
												x14 = bsl_w(t169, t170, x14);
											}
										}
										let t172 = and_r(t70, live);
										let t173 = i637701ddcd8f5bb7(l, lid0, t172, &mut (*x0), x13, x15);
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

/// `blk`.
#[inline(always)]
pub(super) unsafe fn ia80f21088587b443(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i18359fdf48c65428(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `stat_items`.
#[inline(never)]
pub(super) unsafe fn ia8460821a6031a8c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `src_item`.
#[inline(never)]
pub(super) unsafe fn ia84646d68a8249e1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, mut x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [[Z; 8]; 16];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 40);
	let t5 = id98c1ebc14e880b5(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on(live, t6);
	x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on(live, t6);
	x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on(live, t6);
	x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on(live, t6);
	x4_16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w(x4_16, live);
	let t13 = ix_on(live, t6);
	x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on(live, t6);
	x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on(live, t6);
	x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on(live, t6);
	x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on(live, t6);
	x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on(live, t6);
	x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on(live, t6);
	x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on(live, t6);
	x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on(live, t6);
	x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on(live, t6);
	x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = and_r(t23, t24);
		if !any(&t23) { break; }
		x6 = sub_r(x4_36, x4_32);
		let mut t25 = [[0u8; 64]; 32];
		let t26 = words8(x4_0);
		let t27 = words8(x4_4);
		let t28 = words8(x4_8);
		let t29 = words8(x4_12);
		let t30 = words16(x4_16);
		let t31 = words8(x4_24);
		let t32 = words8(x4_28);
		let t33 = words8(x4_32);
		let t34 = words8(x4_36);
		let t35 = words8(x4_40);
		let t36 = words8(x4_44);
		let t37 = words8(x4_48);
		let t38 = words8(x4_52);
		let t39 = words8(x4_56);
		let t40 = words8(x4_60);
		for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		x7 = if50e7ae5de1ee75d(l, lid0, t23, t25.as_ptr() as *const u8, 0u32);
		let t41 = add_r(x6, x7);
		let t42 = clt_r(x1, t41);
		let t43 = ix_on(t23, t0);
		let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 40);
		let t45 = splat(x5.wrapping_add(1u32));
		let t46 = ceq_r(t45, t44);
		let t47 = orr_r(t42, t46);
		let t48 = and_r(t23, t47);
		if any(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, *x3);
			let mut t50 = [Z; 8];
			let t51 = and_r(t48, *x3);
			let t52 = bic_r(t48, *x3);
			if any(&t51) {
				let t53 = i37fe9192d745a96a(l, lid0, t51, x4_16);
				let t54 = add_r(t53, x1);
				let t55 = sub_r(t54, x6);
				let t56 = splat(1u32);
				let t57 = i1aae886c4512f3bb(l, lid0, t51, x4_16, t55, t56);
				let t58: [uint32x4_t; 8] = lo(t57);
				t50 = bsl_r(t51, t58, t50);
			}
			{
				let t59 = add_r(x4_32, x1);
				t50 = bsl_r(t52, t59, t50);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t60 = [[0u8; 64]; 32];
			let t61 = words8(x4_0);
			let t62 = words8(x4_4);
			let t63 = words8(x4_8);
			let t64 = words8(x4_12);
			let t65 = words16(x4_16);
			let t66 = words8(x4_24);
			let t67 = words8(x4_28);
			let t68 = words8(x4_32);
			let t69 = words8(x4_36);
			let t70 = words8(x4_40);
			let t71 = words8(x4_44);
			let t72 = words8(x4_48);
			let t73 = words8(x4_52);
			let t74 = words8(x4_56);
			let t75 = words8(x4_60);
			for j in 0..32 { (t60[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t61[j]); (t60[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t62[j]); (t60[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t63[j]); (t60[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t64[j]); (t60[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t65[32 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8); (t60[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t66[j]); (t60[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t67[j]); (t60[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t68[j]); (t60[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t69[j]); (t60[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t70[j]); (t60[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t71[j]); (t60[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t72[j]); (t60[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t73[j]); (t60[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t74[j]); (t60[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t75[j]); }
			let t76 = words8(t48);
			for j in 0..32 { if t76[j] != 0 { res[j] = (((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = bic_r(live, t48);
		}
		let t77 = and_r(t23, live);
		if any(&t77) {
			let t78 = add_r(x6, x7);
			x1 = sub_r(x1, t78);
			let t79 = ix_on(t77, t0);
			let t80 = ld_u64(x0b as *const u8, t79, 40);
			let t81 = id98c1ebc14e880b5(l, lid0, t77, t80, x4_40);
			let t82 = ix_on(t77, t6);
			x4_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t82, 64);
			let t83 = ix_on(t77, t6);
			x4_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t83, 64);
			let t84 = ix_on(t77, t6);
			x4_8 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(8) as *const u8, t84, 64);
			let t85 = ix_on(t77, t6);
			x4_12 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(12) as *const u8, t85, 64);
			let t86 = ix_on(t77, t6);
			x4_16 = ld_u64((t81.as_ptr() as *const u8).wrapping_add(16) as *const u8, t86, 64);
			let t87 = addrs_w(x4_16, t77);
			let t88 = ix_on(t77, t6);
			x4_24 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(24) as *const u8, t88, 64);
			let t89 = ix_on(t77, t6);
			x4_28 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(28) as *const u8, t89, 64);
			let t90 = ix_on(t77, t6);
			x4_32 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(32) as *const u8, t90, 64);
			let t91 = ix_on(t77, t6);
			x4_36 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(36) as *const u8, t91, 64);
			let t92 = ix_on(t77, t6);
			x4_40 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(40) as *const u8, t92, 64);
			let t93 = ix_on(t77, t6);
			x4_44 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(44) as *const u8, t93, 64);
			let t94 = ix_on(t77, t6);
			x4_48 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(48) as *const u8, t94, 64);
			let t95 = ix_on(t77, t6);
			x4_52 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(52) as *const u8, t95, 64);
			let t96 = ix_on(t77, t6);
			x4_56 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(56) as *const u8, t96, 64);
			let t97 = ix_on(t77, t6);
			x4_60 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(60) as *const u8, t97, 64);
		}
		let t98 = and_r(t23, live);
		let t99 = x5;
		x5 = x5.wrapping_add(1u32);
		t23 = and_r(t23, live);
	}
	res
}

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn ia90c3fa83ddc9eee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ia800fe4fb18a56c6(l, lid0, live, x0, x1, x2);
	let t0 = ib712165d8ddf0440(l, lid0, live, x0, x1, x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = add64(x1, splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, t3);
	return res;
}

/// `merge_xpasses_more`.
#[inline(never)]
pub(super) unsafe fn ia962123739c693e7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t12 = and_r(t11, live);
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i8f5c2dc3a8947b95(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = i11425e1f0f4cc7b9(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i7dceeecfd324d02c(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i700a268a2eaa4296(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = mul_r(t21, t22);
	let t24 = splat(32u32);
	x10 = i11425e1f0f4cc7b9(l, lid0, live, t18, t24, t23);
	res = orr_r(x9, x10);
	return res;
}

/// `state_has`.
#[inline(always)]
pub(super) unsafe fn ia96d397594f97795(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ibd09d064221bb32a(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `ukl_atomic_cas`.
#[inline(never)]
pub(super) unsafe fn ia9da20a60c01aec5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = [vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4)), vld1q_u32(t3.as_ptr().add(8)), vld1q_u32(t3.as_ptr().add(12)), vld1q_u32(t3.as_ptr().add(16)), vld1q_u32(t3.as_ptr().add(20)), vld1q_u32(t3.as_ptr().add(24)), vld1q_u32(t3.as_ptr().add(28))];
	return res;
}

/// `rel_seal`.
#[inline(never)]
pub(super) unsafe fn iaa658ab439775097(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = [Z; 8];
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(65535)));
	let t7: [uint32x4_t; 8] = lo(x1);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	let t9 = add64(t8, splat64(16u64));
	sta_u16(t9, live, t6);
	let t10 = ceq_r(x2, t0);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	let t16 = splat(32u32);
	let t17 = add_r(x1, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x0, cat_w(t18, [Z; 8]));
	sta_u32(t19, live, t11);
	let t20 = splat(36u32);
	let t21 = add_r(x1, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	sta_u32(t23, live, x3);
	let t24 = iee18d63e4ba89977(l, lid0, live, x0, x1);
	let t25 = splat(12u32);
	let t26 = add_r(x1, t25);
	let t27: [uint32x4_t; 8] = lo(t26);
	let t28 = add64(x0, cat_w(t27, [Z; 8]));
	sta_u32(t28, live, t24);
	let t29 = splat(4u32);
	let t30 = add_r(x1, t29);
	let t31: [uint32x4_t; 8] = lo(t30);
	let t32 = add64(x0, cat_w(t31, [Z; 8]));
	let t33 = lda_u32(t32, live);
	let t34 = splat(1u32);
	let t35 = orr_r(t33, t34);
	sta_u32(t32, live, t35);
}

/// `k0_pass_scan_items_n`.
#[inline(always)]
pub(super) unsafe fn iabf8a19d797feadd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_relation`.
#[inline(never)]
pub(super) unsafe fn iac31ac279da8eb66(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(x0b as usize as u64), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i2380493c96f13000(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
			t9 = and_r(t9, live);
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = and_r(t9, t11);
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12 = i2cfca9fa281bc41a(l, lid0, live, x0b, x0i, x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_kind`.
#[inline(always)]
pub(super) unsafe fn iac67238e39bcd2b6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4241e26883c84136(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = and_r(t0, t1);
	return res;
}

/// `phase_dscan`.
#[inline(never)]
pub(super) unsafe fn iac89ba13b78abf0e(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(1u32);
	let t4 = sub_r(t2, t3);
	x5 = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6)));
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
		let mut t10 = [Z; 16];
		let t11 = mvn_r(t9);
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 40);
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t18 = add_r(t16, t17);
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20 = add64(t14, cat_w(t19, [Z; 8]));
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = ib3242d04c1fac47d(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = add64(x6, x10_0);
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 40);
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			sta_u64(t34, t24, t25);
		}
		x6 = add64(x6, x10_8);
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t35 = iota(x2);
		let t36 = [Z; 8];
		let t37 = cne_r(t35, t36);
		let t38 = and_r(live, t37);
		{
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t39 = iota(x1i);
			let t40 = ix_on(live, t39);
			let t41 = ld_u64(x1b as *const u8, t40, 40);
			let t42 = ix_on(live, t39);
			let t43 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = mul_r(t44, x5);
			let t46 = add_r(t43, t45);
			let t47: [uint32x4_t; 8] = lo(t46);
			let t48 = add64(t41, cat_w(t47, [Z; 8]));
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = add64(t51, splat64(40u64));
			sta_u64(t52, live, x6);
		}
	}
}

/// `k0_pass_stmts_items_inner`.
#[inline(never)]
pub(super) unsafe fn iac9814d1e67d5b93(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = if9c7051a4244f58b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn iacc438dcb7f15039(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifc3b415854bb4f11(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i78ad720d6cd5c0eb(l, lid0, live, t23, t25, t30);
		let t32 = if10ad79210918743(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = if10ad79210918743(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i1247c69c0756d331(l, lid0, t36, x12, t37);
			i7051985969fea662(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i32c6edf0058cd6df(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = i2f55bcabb67d7702(l, lid0, t45, t48, t1, t50, t52);
			i3aaea964bd572705(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn iacc9df14adc5a623(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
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
			(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t48 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t49: [uint32x4_t; 8] = lo(t47);
				let t50 = add64(t46, cat_w(t49, [Z; 8]));
				let t51 = lda_u8(t50, t38);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32)));
				let t53 = orr_r((*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0], t52);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t54 = and_r(t38, live);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = bic_r(live, t19);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i4741ef940fca6ace(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t64 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
						let t78 = i4741ef940fca6ace(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = i4741ef940fca6ace(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i4741ef940fca6ace(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i4741ef940fca6ace(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i4741ef940fca6ace(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = i50521b52d938536f(l, lid0, t90, x0b, x0i, &mut (*x1));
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
							let t97 = i4741ef940fca6ace(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = bic_r(live, t90);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t100 = sub_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t101 = i4741ef940fca6ace(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `sk_vlen`.
#[inline(never)]
pub(super) unsafe fn iacebe593eac14019(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words16(x0);
				let mut x0_j: u64 = (t3[32 + j] as u64) << 32 | t3[j] as u64;
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words16(x0);
				t6[j] = x0_j as u32;
				t6[32 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs16(t6);
				let mut t7 = words8(x1);
				t7[j] = x1_j as u32;
				x1 = regs8(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = and_r(t0, t8);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = sub_r(x1, t0);
		let t10 = and_r(t0, live);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `merge_seal_inner`.
#[inline(never)]
pub(super) unsafe fn iad405da41a3426e5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = i1a6450ccb336631b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = mvn_r(t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			i11326ec98f893ca5(l, lid0, t23, t10.as_ptr() as *const u8, 0u32, x12);
		}
		let t24 = splat64(0u64);
		i0dfbdb407578840f(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, t24);
	}
}

/// `cache_open_open_inner`.
#[inline(never)]
pub(super) unsafe fn iad8094aa99f05621(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let [mut x7, mut x9, mut x12] = [[Z; 8]; 3];
	let mut x10 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		x11 = (arg2 as *const u64).read_unaligned();
		let t14 = add64(x10, splat64(336u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = eq64(t16, splat64(0u64));
		let t18 = add64(x10, splat64(328u64));
		let t19: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(x11));
		x12 = and_r(t17, t21);
		let t22 = add64(x10, splat64(320u64));
		let t23: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t24 = splat64(64u64);
		sta_u64(t22, live, t24);
		let mut t25 = [Z; 8];
		let t26 = and_r(live, x12);
		let t27 = bic_r(live, x12);
		{
			let t28 = splat(1u32);
			t25 = bsl_r(t26, t28, t25);
		}
		{
			t25 = bsl_r(t27, t0, t25);
		}
		let t29 = add64(x10, splat64(344u64));
		let t30: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(344u64 as u64 as usize));
		let t31 = cat_w(lo(t25), [Z; 8]);
		sta_u64(t29, live, t31);
		let t32 = mvn_r(x12);
		let t33 = and_r(live, t32);
		{
			let t34 = add64(x10, splat64(352u64));
			let t35: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(352u64 as u64 as usize));
			let t36 = splat64(0u64);
			sta_u64(t34, t33, t36);
			let t37 = add64(x10, splat64(360u64));
			let t38: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(360u64 as u64 as usize));
			sta_u64(t37, t33, t36);
			let t39 = add64(x10, splat64(368u64));
			let t40: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(368u64 as u64 as usize));
			sta_u64(t39, t33, t36);
			let t41 = add64(x10, splat64(376u64));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(376u64 as u64 as usize));
			sta_u64(t41, t33, t36);
			let t43 = add64(x10, splat64(328u64));
			let t44: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
			sta_u64(t43, t33, t36);
		}
		let t45 = add64(x10, splat64(336u64));
		let t46: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t47 = splat64(1u64);
		sta_u64(t45, live, t47);
	}
}

/// `merge_ranges_items_n`.
#[inline(never)]
pub(super) unsafe fn iadfe0ca961228a6e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = if10ad79210918743(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = splat(8u32);
		let t18 = add_r(t16, t17);
		let t19 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t23 = mul_r(t21, t22);
		let t24: [uint32x4_t; 8];
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = i2c2ad28c3ac66fa3(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `order_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn iae1a56953ab9215e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = i90e8af48ed1fa73e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn iae4d8f4268689f07(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	x9 = i83d9bf3407295086(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `reach`.
#[inline(never)]
pub(super) unsafe fn iae516e720b855b45(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = and_r(t0, live);
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: [uint32x4_t; 8] = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = i39c513c2370af15b(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `phase_gone`.
#[inline(never)]
pub(super) unsafe fn iae63bf34628b3abc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [[Z; 8]; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = splat(24u32);
	let t10 = i2f55bcabb67d7702(l, lid0, live, t4, t9, t6, t8);
	let t11 = splat(4u32);
	let t12 = mul_r(t11, x3);
	let t13 = add_r(t10, t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15 = add64(t2, cat_w(t14, [Z; 8]));
	x4 = lda_u32(t15, live);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x1b as *const u8, t16, 64);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 64);
	let t20 = mul_r(t11, x4);
	let t21 = add_r(t19, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(t17, cat_w(t22, [Z; 8]));
	let t24 = lda_u32(t23, live);
	let t25 = i600118e70514e752(l, lid0, live, x1b, x1i, t24);
	let t26 = iota(0u32);
	let t27 = ix_on(live, t26);
	x5_0 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t27, 24);
	let t28 = ix_on(live, t26);
	x5_16 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 24);
	let t29 = ix_on(live, t26);
	x5_20 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(20) as *const u8, t29, 24);
	x6 = sub_r(x3, x5_0);
	let t30 = cge_r(x6, x5_16);
	let t31 = and_r(live, t30);
	{
		live = bic_r(live, t31);
	}
	if any(&live) {
		let t32 = id9cd7abb8bfde04c(l, lid0, live, x2);
		let t33 = add_r(x5_20, x6);
		let t34 = i13fa9d064379a817(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		ibe63902c5277cddd(l, lid0, live, x2, t32, t33, 0u32, t34);
		let t35 = id9cd7abb8bfde04c(l, lid0, live, x2);
		let t36 = add_r(x5_20, x6);
		let t37 = ix_on(live, t0);
		let t38 = ld_u64(x1b as *const u8, t37, 64);
		let t39 = ix_on(live, t0);
		let t40 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t39, 64);
		let t41 = mul_r(t11, x4);
		let t42 = add_r(t40, t41);
		let t43: [uint32x4_t; 8] = lo(t42);
		let t44 = add64(t38, cat_w(t43, [Z; 8]));
		let t45 = lda_u32(t44, live);
		let t46 = cat_w(lo(t45), [Z; 8]);
		ibe63902c5277cddd(l, lid0, live, x2, t35, t36, 1u32, t46);
	}
}

/// `clif_f16_size`.
#[inline(never)]
pub(super) unsafe fn iaf7869dd668e0a0c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i444cc91c20f6174f(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = and_r(lo(x3), t0);
	let t2 = ne64(cat_w(t1, [Z; 8]), splat64(0u64));
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8: [uint32x4_t; 8];
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words8(t7);
			let mut t11 = [0u32; 32];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat(t10[j]);
				let t14 = iea075fc73dd7856a(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs8(t11);
		} else {
			t8 = iea075fc73dd7856a(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `order_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn iaf9fd41f2b6bc337(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_112, mut x6_120] = [[Z; 8]; 3];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i51d2bb07a337a1fd(l, lid0, live, arg0, x1, x2);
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
	x7 = ia80f21088587b443(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, x6_120);
	let t11 = bic_r(live, x6_120);
	{
		let t12 = [Z; 8];
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let t13: [uint32x4_t; 8];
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
				let t23 = ief2a7f47b6ddd250(l, lid0, splat(u32::MAX), t20, t21, t22);
				t18[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t13 = regs8(t18);
		} else {
			t13 = ief2a7f47b6ddd250(l, lid0, t11, x7, x6_112, x6_92);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `rr_leaf`.
#[inline(never)]
pub(super) unsafe fn iafad3afdac4d2dbc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i3dcd0291c597b7f1(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = add64(x0, splat64(8u64));
		let t5 = lda_u64(t4, t2);
		let t6 = add64(x0, splat64(32u64));
		let t7 = ieb153e3e9dbe5727(l, lid0, t2, t5, t6, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `cache_col`.
#[inline(never)]
pub(super) unsafe fn ib035e9504b977730(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = add64(t1, splat64(8u64));
	let t3 = add64(t2, splat64(2u32.wrapping_mul(x2) as u64));
	res = lda_u16(t3, live);
	return res;
}

/// `own_same`.
#[inline(never)]
pub(super) unsafe fn ib057afa6a1bf10cc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x5);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = add64(x4, splat64((x6 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = ia31a4da70d521400(l, lid0, t0, x0, x1, x2, t4);
		let t6 = add64(x4, splat64((x6 as u64).wrapping_mul(4u64)));
		let t7 = lda_u32(t6, t0);
		let t8 = ia31a4da70d521400(l, lid0, t0, x0, x1, x3, t7);
		let t9 = ne64(t5, t8);
		let t10 = and_r(t0, t9);
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t0, live);
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib204834f93167e1b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = id9499c76516ca9ec(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_column`.
#[inline(never)]
pub(super) unsafe fn ib25ca9fbf11f2ca0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i180dcd96710880d0(l, lid0, live, x0, x1, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = ie928adbf378edc63(l, lid0, live, x0, x1, 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i180dcd96710880d0(l, lid0, live, x0, x1, 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32)));
	let t5 = sub_r(t3, t4);
	let t6 = splat(1024u32);
	x5 = ic66877c3eb8a5d9c(l, lid0, live, t5, t6);
	let t7 = ie928adbf378edc63(l, lid0, live, x0, x1, x2);
	let t8 = mul_r(x5, t7);
	res = add_r(x4, t8);
	return res;
}

/// `clif_f16_number`.
#[inline(never)]
pub(super) unsafe fn ib29708523b2e9ef4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	let t1 = ib25ca9fbf11f2ca0(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = i9c65404face42682(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = i180dcd96710880d0(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = and_r(live, t5);
	{
		res = bsl_r(t6, x3, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t7 = i498a9977565b0dbe(l, lid0, live, x0, x1, 0u32, x2);
		x5 = lo(t7);
		let t8 = sub_r(x3, x4);
		let t9 = i180dcd96710880d0(l, lid0, live, x0, x1, 80u32);
		let t10 = mul_r(t8, t9);
		let t11 = add_r(x4, t10);
		let t12 = add_r(t11, x5);
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_tg_exclusive_sum_u64`.
#[inline(never)]
pub(super) unsafe fn ib3242d04c1fac47d(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		x9 = i425091208f432911(l, lid0, x7, x8);
		if ((x4) as u64 + 31) < ((x8) as u64) {
		} else if (((x4) as u64 + 31) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = add64(x7, x9);
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = and_r(live, t2);
			{
				let t4 = add64(x7, x9);
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(31u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		{
			let t9: [uint32x4_t; 8] = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t12)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	let t16 = add64(splat64(x10), x7);
	x14_0 = sub64(t16, x0);
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 32];
	let t18 = words16(x14_0);
	for j in 0..32 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[32 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `phase_parts`.
#[inline(never)]
pub(super) unsafe fn ib37f3fd4e8f68ffd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) {
	let mut x6 = [[0u8; 48]; 32];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [[Z; 8]; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i600118e70514e752(l, lid0, live, x1b, x1i, x4);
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
	for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = i13fa9d064379a817(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words8(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = i4d8345ed1d9c35fb(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = i4d8345ed1d9c35fb(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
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
		if !(x7 < 6u32) { break; }
		let t23 = i336ea059f4954a88(l, lid0, live, x3);
		let t24 = ix_on(live, t1);
		let t25 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t24, 48);
		ibe63902c5277cddd(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `src_diff`.
#[inline(never)]
pub(super) unsafe fn ib4181d556e18a994(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i1bcaf7f851e93a68(l, lid0, t4, t6, x1);
		res = bsl_r(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = ia84646d68a8249e1(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let mut t9 = [Z; 8];
		let t10 = and_r(live, x3);
		let t11 = bic_r(live, x3);
		{
			let t12 = splat((-1i32) as u32);
			t9 = bsl_r(t10, t12, t9);
		}
		{
			let t13 = splat(1i32 as u32);
			t9 = bsl_r(t11, t13, t9);
		}
		res = bsl_r(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_seal_items_n`.
#[inline(always)]
pub(super) unsafe fn ib41bc70139ba6a39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn ib45612e0e0b5e3ad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = ic66877c3eb8a5d9c(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	let t6 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t5, t6);
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn ib4739bd6887624cb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = add64(x0, splat64(8u64));
	let t5: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = add64(x0, splat64(32u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = ia800fe4fb18a56c6(l, lid0, live, t6, t7, x1);
	let t9 = add64(x0, splat64(8u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = add64(x0, splat64(32u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = ia90c3fa83ddc9eee(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `merge_passes_inner`.
#[inline(never)]
pub(super) unsafe fn ib58755a833baf505(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [[Z; 8]; 4];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x11_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 40);
		i95e79c5e1697337e(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

