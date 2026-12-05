//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_unicode`.
pub(super) unsafe fn if6fdd22da1a8e9fa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = ix_on(t4, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8: R<2> = lo(x2);
		let t9 = t7 + cat_w(t8, Z2);
		let t10 = lda_u8(t9, t4);
		let t11 = splat(123i32 as u32);
		let t12 = ceq_r(t10, t11);
		t5 = bsl_r(t4, t12, t5);
	}
	let t13 = live & t5;
	if any(&t13) {
		let t14 = splat(1u32);
		let t15 = x2 + t14;
		x3 = bsl_r(t13, t15, x3);
		x4 = bsl_r(t13, x3, x4);
		let mut t16 = t13;
		loop {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = words2(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words2(x4);
					t22[j] = x4_j as u32;
					x4 = regs2(t22);
				}
				break;
			}
			let t23 = ix_on(t16, t0);
			let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 56);
			let t25 = clt_r(x4, t24);
			let t26 = t16 & t25;
			let mut t27: R<2> = t25;
			if any(&t26) {
				let t28 = ix_on(t26, t0);
				let t29 = ld_u64(x0b as *const u8, t28, 56);
				let t30: R<2> = lo(x4);
				let t31 = t29 + cat_w(t30, Z2);
				let t32 = lda_u8(t31, t26);
				let t33 = splat(125i32 as u32);
				let t34 = cne_r(t32, t33);
				t27 = bsl_r(t26, t34, t27);
			}
			t16 = t16 & t27;
			if !any(&t16) { break; }
			let t35 = t16 & live;
			let t36 = x4;
			x4 = x4 - t35;
		}
		let t37 = ix_on(t13, t0);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 56);
		let t39 = clt_r(x4, t38);
		let mut t40 = Z2;
		let t41 = t13 & t39;
		let t42 = t13 & !t39;
		{
			let t43 = x4 + t14;
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, x4, t40);
		}
		x5 = bsl_r(t13, t40, x5);
	}
	let t44 = live & !t5;
	if any(&t44) {
		x3 = bsl_r(t44, x2, x3);
		let t45 = ix_on(t44, t0);
		let t46 = ld_u64(x0b as *const u8, t45, 56);
		let t47 = ix_on(t44, t0);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 56);
		let t49: R<2>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = words4(t46);
			let t52 = words2(x2);
			let t53 = words2(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = regs2(t54);
		} else {
			t49 = ia06205cb649db67e(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = bsl_r(t44, t49, x5);
		x4 = bsl_r(t44, t49, x4);
		let t57 = splat(4294967295u32);
		let t58 = ceq_r(x4, t57);
		let t59 = t44 & t58;
		{
			res = bsl_r(t59, t57, res);
			live = live & !t59;
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t0);
		let t61 = ld_u64(x0b as *const u8, t60, 56);
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words4(t61);
			let t65 = words2(x3);
			let t66 = words2(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = regs2(t67);
		} else {
			t62 = i9d202145cd399286(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t70 = splat(4294967295u32);
		let t71 = ceq_r(x6, t70);
		let t72 = live & t71;
		{
			res = bsl_r(t72, t70, res);
			live = live & !t72;
		}
		if any(&live) {
			let t73 = splat(55296u32);
			let t74 = cge_r(x6, t73);
			let t75 = splat(56320u32);
			let t76 = clt_r(x6, t75);
			let t77 = t74 & t76;
			let t78 = live & t77;
			let mut t79: R<2> = t77;
			if any(&t78) {
				let t80 = splat(1u32);
				let t81 = x5 + t80;
				let t82 = ix_on(t78, t0);
				let t83 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t82, 56);
				let t84 = clt_r(t81, t83);
				t79 = bsl_r(t78, t84, t79);
			}
			let t85 = live & t79;
			let mut t86: R<2> = t79;
			if any(&t85) {
				let t87 = ix_on(t85, t0);
				let t88 = ld_u64(x0b as *const u8, t87, 56);
				let t89: R<2> = lo(x5);
				let t90 = t88 + cat_w(t89, Z2);
				let t91 = lda_u8(t90, t85);
				let t92 = splat(92i32 as u32);
				let t93 = ceq_r(t91, t92);
				t86 = bsl_r(t85, t93, t86);
			}
			let t94 = live & t86;
			let mut t95: R<2> = t86;
			if any(&t94) {
				let t96 = ix_on(t94, t0);
				let t97 = ld_u64(x0b as *const u8, t96, 56);
				let t98 = splat(1u32);
				let t99 = x5 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t97 + cat_w(t100, Z2);
				let t102 = lda_u8(t101, t94);
				let t103 = splat(117i32 as u32);
				let t104 = ceq_r(t102, t103);
				t95 = bsl_r(t94, t104, t95);
			}
			let t105 = live & t95;
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 56);
				let t108 = splat(2u32);
				let t109 = x5 + t108;
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 56);
				let t112: R<2>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = words4(t107);
					let t115 = words2(t109);
					let t116 = words2(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
						t117[j] = t119;
					}
					t112 = regs2(t117);
				} else {
					t112 = ia06205cb649db67e(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t120 = ceq_r(x7, t70);
				let mut t121 = Z2;
				let t122 = t105 & t120;
				let t123 = t105 & !t120;
				{
					t121 = bsl_r(t122, t70, t121);
				}
				if any(&t123) {
					let t124 = ix_on(t123, t0);
					let t125 = ld_u64(x0b as *const u8, t124, 56);
					let t126 = x5 + t108;
					let t127: R<2>;
					let t128 = bits(&t123);
					if t128.count_ones() <= 2 {
						let t129 = words4(t125);
						let t130 = words2(t126);
						let t131 = words2(x7);
						let mut t132 = [0u32; 8];
						let mut t133 = t128;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t129[8 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j], t131[j]);
							t132[j] = t134;
						}
						t127 = regs2(t132);
					} else {
						t127 = i9d202145cd399286(l, lid0, t123, t125, t126, x7);
					}
					t121 = bsl_r(t123, t127, t121);
				}
				x8 = t121;
				let t135 = cge_r(x8, t75);
				let t136 = splat(57344u32);
				let t137 = clt_r(x8, t136);
				let t138 = t135 & t137;
				let t139 = t105 & t138;
				if any(&t139) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t139, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t140 = x6 - t73;
					let t141: R<2> = R(core::array::from_fn(|r| vshlq_u32(t140[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t142 = splat(65536u32);
					let t143 = t142 + t141;
					let t144 = x8 - t75;
					let t145 = t143 + t144;
					res = bsl_r(t139, t145, res);
					live = live & !t139;
				}
			}
			if any(&live) {
				let t146: R<2>;
				let t147 = bits(&live);
				if t147.count_ones() <= 2 {
					let t148 = words2(x6);
					let mut t149 = [0u32; 8];
					let mut t150 = t147;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t148[j]);
						t149[j] = if t151 { u32::MAX } else { 0 };
					}
					t146 = regs2(t149);
				} else {
					t146 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t152 = Z2;
				let t153 = live & t146;
				let t154 = live & !t146;
				{
					t152 = bsl_r(t153, x6, t152);
				}
				{
					t152 = bsl_r(t154, t70, t152);
				}
				res = bsl_r(live, t152, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rel_own_len`.
pub(super) unsafe fn if7097fcf22841b78(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u32(t5, live);
	return res;
}

/// `keys_of`.
pub(super) unsafe fn if71359aadf1d9fd1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 216]; 8] {
	let mut x1 = [[0u8; 216]; 8];
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 216]; 8] = [[0u8; 216]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 216));
	x2 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
	let t6 = t5 + splat64(24u64);
	x3 = lda_u32(t6, live);
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(x5);
		let t9 = clt_r(t8, x3);
		t7 = t7 & t9;
		if !any(&t7) { break; }
		let mut t10 = Z2;
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 48);
		let t13: R<2>;
		let t14 = bits(&t7);
		if t14.count_ones() <= 2 {
			let t15 = words4(t12);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x5);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			t13 = ie9863a6d6cb49d5e(l, lid0, t7, t12, x5);
		}
		let t19 = splat(8u32);
		let t20 = cne_r(t13, t19);
		let t21 = t7 & t20;
		if any(&t21) {
			t10 = t10 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any(&t22) {
			let t23 = ix_on(t22, t3);
			let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 48);
			let t25 = ix_on(t22, t1);
			let t26 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t25, 216);
			let t27: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t28: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			let t32: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t26[r])));
			let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t26[r])));
			let t34 = cat_w(t32, t33);
			let t35 = t31 + t34;
			let t36: R<2>;
			let t37 = bits(&t22);
			if t37.count_ones() <= 2 {
				let t38 = words4(t24);
				let t39 = words4(t35);
				let mut t40 = [0u32; 8];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i0b6ba7e4077188ea(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x5, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8);
					t40[j] = t42;
				}
				t36 = regs2(t40);
			} else {
				t36 = ieb7c7d5648b11926(l, lid0, t22, t24, x5, t35);
			}
			x6 = t36;
			x7 = ceq_r(x6, x2);
			x8 = 0u32;
			let mut t43 = t22;
			loop {
				let t44 = splat(x8);
				let t45 = clt_r(t44, x6);
				let t46 = t45 & x7;
				t43 = t43 & t46;
				if !any(&t43) { break; }
				let t47 = ix_on(t43, t1);
				let t48 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t47, 216);
				let t49: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
				let t50: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
				let t51 = cat_w(lo(t49), lo(t50));
				let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t51;
				let t53 = cat_w(lo(t52), hi(t52));
				let t54: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t48[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t48[r])));
				let t56 = cat_w(t54, t55);
				let t57 = t53 + t56;
				let t58 = t57 + splat64((x8 as u64).wrapping_mul(4u64));
				let t59 = lda_u32(t58, t43);
				let t60 = splat(x8);
				let t61 = ceq_r(t59, t60);
				x7 = bsl_r(t43, t61, x7);
				let t62 = t43 & live;
				let t63 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t64 = x4 | x7;
			x4 = bsl_r(t22, t64, x4);
			let t65 = ix_on(t22, t1);
			let t66 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t65, 216);
			let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t69 = cat_w(lo(t67), lo(t68));
			let t70 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t69;
			let t71 = cat_w(lo(t70), hi(t70));
			let t72: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t66[r])));
			let t73: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t66[r])));
			let t74 = cat_w(t72, t73);
			let t75 = t71 + t74;
			sta_u32(t75, t22, t19);
			let t76 = ix_on(t22, t1);
			let t77 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t76, 216);
			let t78 = t77;
			let t79 = splat(1u32);
			let t80 = t77 + t79;
			let t81 = words2(t1);
			stj_u32(t22, t80, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 216));
			let t82: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t83: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t84 = cat_w(lo(t82), lo(t83));
			let t85 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t84;
			let t86 = cat_w(lo(t85), hi(t85));
			let t87: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t78[r])));
			let t88: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t78[r])));
			let t89 = cat_w(t87, t88);
			let t90 = t86 + t89;
			sta_u32(t90, t22, x6);
		}
		let t91 = t7 & live;
		let t92 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t93 = splat(8u32);
	let t94 = cle_r(x2, t93);
	let t95 = !x4;
	let t96 = t94 & t95;
	let t97 = live & t96;
	if any(&t97) {
		x9 = 0u32;
		let mut t98 = t97;
		loop {
			let t99 = splat(x9);
			let t100 = clt_r(t99, x2);
			t98 = t98 & t100;
			if !any(&t98) { break; }
			let t101 = ix_on(t98, t1);
			let t102 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t101, 216);
			let t103: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t104: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t105 = cat_w(lo(t103), lo(t104));
			let t106 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t105;
			let t107 = cat_w(lo(t106), hi(t106));
			let t108: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t102[r])));
			let t109: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t102[r])));
			let t110 = cat_w(t108, t109);
			let t111 = t107 + t110;
			let t112 = t111 + splat64((x9 as u64).wrapping_mul(4u64));
			let t113 = splat(x9);
			sta_u32(t112, t98, t113);
			let t114 = t98 & live;
			let t115 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t116 = ix_on(t97, t1);
		let t117 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t116, 216);
		let t118: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
		let t119: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
		let t120 = cat_w(lo(t118), lo(t119));
		let t121 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t120;
		let t122 = cat_w(lo(t121), hi(t121));
		let t123: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t117[r])));
		let t124: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t117[r])));
		let t125 = cat_w(t123, t124);
		let t126 = t122 + t125;
		sta_u32(t126, t97, t93);
		let t127 = ix_on(t97, t1);
		let t128 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t127, 216);
		let t129 = t128;
		let t130 = splat(1u32);
		let t131 = t128 + t130;
		let t132 = words2(t1);
		stj_u32(t97, t131, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t132[j] as usize * 216));
		let t133: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
		let t134: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
		let t135 = cat_w(lo(t133), lo(t134));
		let t136 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t135;
		let t137 = cat_w(lo(t136), hi(t136));
		let t138: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t129[r])));
		let t139: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t129[r])));
		let t140 = cat_w(t138, t139);
		let t141 = t137 + t140;
		sta_u32(t141, t97, x2);
	}
	let t142 = ix_on(live, t1);
	let t143 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t142, 216);
	let t144 = words2(t1);
	stj_u32(live, t143, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as *mut u8).add(t144[j] as usize * 216));
	x10 = 0u32;
	let mut t145 = live;
	loop {
		let t146 = splat(x10);
		let t147 = clt_r(t146, x3);
		t145 = t145 & t147;
		if !any(&t145) { break; }
		let mut t148 = Z2;
		let t149 = ix_on(t145, t3);
		let t150 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t149, 48);
		let t151: R<2>;
		let t152 = bits(&t145);
		if t152.count_ones() <= 2 {
			let t153 = words4(t150);
			let mut t154 = [0u32; 8];
			let mut t155 = t152;
			while t155 != 0 {
				let j = t155.trailing_zeros() as usize;
				t155 &= t155 - 1;
				let t156 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, x10);
				t154[j] = t156;
			}
			t151 = regs2(t154);
		} else {
			t151 = ie9863a6d6cb49d5e(l, lid0, t145, t150, x10);
		}
		x11 = t151;
		let t157 = splat(1u32);
		let t158 = x11 & t157;
		let t159 = ceq_r(t158, t0);
		let t160 = t145 & t159;
		if any(&t160) {
			t148 = t148 | t160;
		}
		let t161: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t145[r], live[r]), t148[r])));
		if any(&t161) {
			let t162 = ix_on(t161, t1);
			let t163 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t162, 216);
			let t164: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t165: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t166 = cat_w(lo(t164), lo(t165));
			let t167 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t166;
			let t168 = cat_w(lo(t167), hi(t167));
			let t169: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t163[r])));
			let t170: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t163[r])));
			let t171 = cat_w(t169, t170);
			let t172 = t168 + t171;
			sta_u32(t172, t161, x11);
			let t173 = ix_on(t161, t3);
			let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 48);
			let t175 = ix_on(t161, t1);
			let t176 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t175, 216);
			let t177: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t178: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t179 = cat_w(lo(t177), lo(t178));
			let t180 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t179;
			let t181 = cat_w(lo(t180), hi(t180));
			let t182: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t176[r])));
			let t183: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t176[r])));
			let t184 = cat_w(t182, t183);
			let t185 = t181 + t184;
			let t186: R<2>;
			let t187 = bits(&t161);
			if t187.count_ones() <= 2 {
				let t188 = words4(t174);
				let t189 = words4(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t187;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = i0b6ba7e4077188ea(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8, x10, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t186 = regs2(t190);
			} else {
				t186 = ieb7c7d5648b11926(l, lid0, t161, t174, x10, t185);
			}
			let t193 = ix_on(t161, t1);
			let t194 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t193, 216);
			let t195: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t196: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t197 = cat_w(lo(t195), lo(t196));
			let t198 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t197;
			let t199 = cat_w(lo(t198), hi(t198));
			let t200: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t194[r])));
			let t201: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t194[r])));
			let t202 = cat_w(t200, t201);
			let t203 = t199 + t202;
			sta_u32(t203, t161, t186);
			let t204 = ix_on(t161, t1);
			let t205 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t204, 216);
			let t206 = t205;
			let t207 = t205 + t157;
			let t208 = words2(t1);
			stj_u32(t161, t207, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t208[j] as usize * 216));
		}
		let t209 = t145 & live;
		let t210 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t211 = words2(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t211[j] as usize * 216));
	x12 = 0u32;
	let mut t212 = live;
	loop {
		let t213 = splat(x12);
		let t214 = clt_r(t213, x3);
		t212 = t212 & t214;
		if !any(&t212) { break; }
		let t215 = ix_on(t212, t1);
		let t216 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t215, 216);
		let t217 = ix_on(t212, t3);
		let t218 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t217, 48);
		let t219 = t218 + splat64(12u64);
		let t220 = lda_u32(t219, t212);
		let t221 = cne_r(t220, t0);
		let t222 = t212 & t221;
		let mut t223: R<2> = t221;
		if any(&t222) {
			let t224 = ix_on(t222, t3);
			let t225 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t224, 48);
			let t226: R<2>;
			let t227 = bits(&t222);
			if t227.count_ones() <= 2 {
				let t228 = words4(t225);
				let mut t229 = [0u32; 8];
				let mut t230 = t227;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t228[8 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, x12);
					t229[j] = t231;
				}
				t226 = regs2(t229);
			} else {
				t226 = ie9863a6d6cb49d5e(l, lid0, t222, t225, x12);
			}
			let t232 = splat(32u32);
			let t233 = ceq_r(t226, t232);
			t223 = bsl_r(t222, t233, t223);
		}
		let mut t234 = Z2;
		let t235 = t212 & t223;
		let t236 = t212 & !t223;
		{
			let t237 = splat(1u32);
			t234 = bsl_r(t235, t237, t234);
		}
		{
			t234 = bsl_r(t236, t0, t234);
		}
		let t238 = t216 + t234;
		let t239 = words2(t1);
		stj_u32(t212, t238, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t239[j] as usize * 216));
		let t240 = t212 & live;
		let t241 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t242 = ix_on(live, t1);
	let t243 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t242, 216);
	let t244 = ix_on(live, t3);
	let t245 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t244, 48);
	let t246 = t245 + splat64(12u64);
	let t247 = lda_u32(t246, live);
	let t248 = splat(3u32);
	let t249 = ceq_r(t247, t248);
	let mut t250 = Z2;
	let t251 = live & t249;
	let t252 = live & !t249;
	{
		t250 = bsl_r(t251, x2, t250);
	}
	{
		t250 = bsl_r(t252, t0, t250);
	}
	let t253 = t243 + t250;
	let t254 = words2(t1);
	stj_u32(live, t253, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t254[j] as usize * 216));
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)) as *const [u8; 216]).read_unaligned(); } }
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn if71d5b67cf53d272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fr_stride`.
#[inline]
pub(super) unsafe fn if736152a29a6eb13(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(324usize) as *const u32).read_unaligned();
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn if760e5411abc21d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idfa1a83c27d7ed48(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `house_probe_inner`.
pub(super) unsafe fn if77c7b32f4ca79ce(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z2; 6];
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = i1985c62cc6a5e372(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x16);
	let t15 = Z2;
	x20 = t15;
	x21 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = i411829d62076c300(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z2;
		let t21 = !t19;
		{
			let t22 = splat(1u32);
			t20 = bsl_r(t19, t22, t20);
		}
		{
			t20 = bsl_r(t21, t15, t20);
		}
		x20 = x20 + t20;
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26 = clt_r(t24, t25);
		t23 = t23 & t26;
		if !any(&t23) { break; }
		let t27 = i411829d62076c300(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z2;
		let t29 = t23 & t27;
		let t30 = t23 & !t27;
		{
			let t31 = splat(1u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			t28 = bsl_r(t30, t15, t28);
		}
		let t32 = x20 + t28;
		x20 = bsl_r(t23, t32, x20);
		let t33 = t23 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36 = ceq_r(t35, t15);
		let t37 = live & t36;
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = ifdd8b38b53c3bef1(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t39)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43 = clt_r(t41, t42);
		let mut t44: R<2> = t43;
		if any(&t43) {
			let t45 = i411829d62076c300(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = bsl_r(t43, t45, t44);
		}
		let mut t46 = Z2;
		let t47 = !t44;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t44, t48, t46);
		}
		{
			t46 = bsl_r(t47, t15, t46);
		}
		x27 = t46;
		let t49 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51 = cne_r(x27, t15);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53 = t51 & t52;
		if any(&t53) {
			let t54 = splat(x23);
			let t55 = t54 + x24;
			x29 = t55 + x28_0;
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<4>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = regs4(t58);
				} else {
					t56 = ia800141171dd07c5(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = words2(x29);
					let t64 = words4(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					i7c9459bd73b0d288(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<4>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 16];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[8 + j] = (t74 >> 32) as u32;
					}
					t69 = regs4(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = i1c5ec8f209decd30(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = words2(x29);
					let t79 = words4(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					i7c9459bd73b0d288(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			ifdb3816370b19eb4(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 7) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 7) < ((x19) as u64) {
			let t86 = cne_r(x27, t15);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88 = t86 & t87;
			let mut t89 = Z2;
			let t90 = !t88;
			{
				let t91 = splat(1u32);
				t89 = bsl_r(t88, t91, t89);
			}
			{
				t89 = bsl_r(t90, t15, t89);
			}
			let t92: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
			let t93 = words2(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95 = clt_r(t41, t94);
			let t96 = live & t95;
			{
				let t97 = cne_r(x27, t15);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99 = t97 & t98;
				let mut t100 = Z2;
				let t101 = t96 & t99;
				let t102 = t96 & !t99;
				{
					let t103 = splat(1u32);
					t100 = bsl_r(t101, t103, t100);
				}
				{
					t100 = bsl_r(t102, t15, t100);
				}
				let t104: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
				let t105 = words2(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `xctx`.
pub(super) unsafe fn if794bd387916a327(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [[u8; 120]; 8] {
	let mut x3 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 104);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t4[j] as usize * 120));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 120));
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t7, 104);
	let t9 = words2(t3);
	stj_u32(live, t8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x1b.wrapping_add(220u64 as usize) as *const u8, t11, 312);
	let t13 = words2(t3);
	stj_u32(live, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t13[j] as usize * 120));
	let t14 = ix_on(live, t10);
	let t15 = ld_u32(x1b.wrapping_add(228u64 as usize) as *const u8, t14, 312);
	let t16 = splat(1u32);
	let t17 = t15 - t16;
	let t18 = words2(t3);
	stj_u32(live, t17, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t18[j] as usize * 120));
	let t19 = ix_on(live, t10);
	let t20 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t19, 312);
	let t21 = words2(t3);
	stj_u32(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t21[j] as usize * 120));
	let t22 = ix_on(live, t10);
	let t23 = ld_u32(x1b as *const u8, t22, 312);
	let t24 = words2(t3);
	stj_u32(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t24[j] as usize * 120));
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t25, 312);
	let t27 = splat(112u32);
	let t28 = t26 + t27;
	let t29 = splat64(x2 as usize as u64);
	let t30 = i1c43e472eaa43ec5(l, lid0, live, t29, t28, 8u32);
	let t31 = words2(t3);
	stj_u32(live, t30, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t31[j] as usize * 120));
	let t32 = words2(live);
	for j in 0..8 { if t32[j] != 0 { core::ptr::copy((x1b.wrapping_add(232u64 as usize) as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(312)), ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 80); } }
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `desc_row`.
pub(super) unsafe fn if848443cd3faf8ea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = words4(x3);
				let mut x3_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x4);
				let mut x4_j: u32 = t9[j];
				let t10 = words2(x5);
				let mut x5_j: u32 = t10[j];
				let t11 = words2(x6);
				let mut x6_j: u32 = t11[j];
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((x6_j) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u32);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t12 = words2(x4);
				t12[j] = x4_j as u32;
				x4 = regs2(t12);
				let mut t13 = words2(x5);
				t13[j] = x5_j as u32;
				x5 = regs2(t13);
				let mut t14 = words2(x6);
				t14[j] = x6_j as u32;
				x6 = regs2(t14);
			}
			break;
		}
		let t15 = clt_r(x4, x5);
		t4 = t4 & t15;
		if !any(&t4) { break; }
		let t16 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t16[r], vdupq_n_s32(-1))));
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t19 = cat_w(t17, t18);
		let t20 = x3 + t19;
		let t21 = lda_u32(t20, t4);
		let t22 = clt_r(t21, x1);
		let t23 = t4 & t22;
		{
			let t24 = splat(1u32);
			let t25 = x6 + t24;
			x4 = bsl_r(t23, t25, x4);
		}
		let t26 = t4 & !t22;
		{
			x5 = bsl_r(t26, x6, x5);
		}
	}
	let t27 = clt_r(x4, x2);
	let t28 = live & t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t32 = cat_w(t30, t31);
		let t33 = x3 + t32;
		let t34 = lda_u32(t33, t28);
		let t35 = ceq_r(t34, x1);
		t29 = bsl_r(t28, t35, t29);
	}
	let mut t36 = Z4;
	let t37 = live & t29;
	let t38 = live & !t29;
	{
		let t39: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t40: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t41 = cat_w(t39, t40);
		let t42 = x3 + t41;
		t36 = bsl_w(t37, t42, t36);
	}
	{
		let t43 = splat64(0u64);
		t36 = bsl_w(t38, t43, t36);
	}
	res = t36;
	return res;
}

/// `delta_set_grid`.
pub(super) unsafe fn if86a1b14a932516f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `tot_b`.
#[inline]
pub(super) unsafe fn if8cd1d344a5c367a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `state_end`.
pub(super) unsafe fn if8e58b7d7ca0a856(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i0c25d7190dd22c24(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(7);
		let t6 = words2(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `delta_runs_cap`.
pub(super) unsafe fn if90636a8eaa64427(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = if4bac6e5356afdfa(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

/// `rr_view`.
pub(super) unsafe fn if90ce4306912dfb4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
	x4 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
	x5 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
	x6 = ((x3 | x4.wrapping_shl(4u32 as u32)) | x5.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		x6 = x6 | ((x0.wrapping_add((32u32.wrapping_add(x7) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x7)) as u32);
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i020a41f1fc91f3cf(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		(x2.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t1 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t2 = i020a41f1fc91f3cf(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
	(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
	let t3 = i020a41f1fc91f3cf(l, lid0, live, x0, 44u64);
	(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3));
	(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4));
	(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4).wrapping_add(x5));
	let t4 = i020a41f1fc91f3cf(l, lid0, live, x0, 40u64);
	(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t5 = i020a41f1fc91f3cf(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		(x2.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5);
		let t6 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t7 = i020a41f1fc91f3cf(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
	let t8 = i020a41f1fc91f3cf(l, lid0, live, x0, 80u64);
	(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
	let t9 = i020a41f1fc91f3cf(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9.wrapping_add(1u32));
	let t10: u32;
	if ((x1) > (((x8) as u64))) {
		t10 = x8.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t10 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
}

/// `atoms_find`.
pub(super) unsafe fn if958850ad45ce17b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u64) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2.wrapping_shr(32u64 as u32) as u32;
	x8 = (x2 as u32) & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x9 = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u32).read_unaligned();
		if ((x9) == (0u32)) {
			let t3 = splat(4294967295u32);
			res = bsl_r(t1, t3, res);
			live = live & !t1;
		}
		let t4 = t1 & live;
		if any(&t4) {
			x10 = x9.wrapping_sub(1u32);
			let mut t5: bool = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x7;
			if t5 {
				t5 = x10 >= x3;
			}
			let mut t6: bool = t5;
			if t6 {
				t6 = x10 < x4;
			}
			let mut t7 = splat(if t6 { u32::MAX } else { 0 });
			if (t6) {
				let t8: R<2>;
				let t9 = bits(&t4);
				if t9.count_ones() <= 2 {
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i7bca001e97112e3f(l, lid0, splat(u32::MAX), x0, x10.wrapping_sub(x3), x1);
						t10[j] = vgetq_lane_u32::<0>(t12[0]);
					}
					t8 = regs2(t10);
				} else {
					t8 = i7bca001e97112e3f(l, lid0, t4, x0, x10.wrapping_sub(x3), x1);
				}
				t7 = t8;
			}
			let t13 = t4 & t7;
			{
				let t14 = splat(x10);
				res = bsl_r(t13, t14, res);
				live = live & !t13;
			}
		}
		let t15 = t1 & live;
		x8 = x8.wrapping_add(1u32) & x5;
		t1 = t1 & live;
	}
	res
}

/// `wv_hole`.
pub(super) unsafe fn if95e4e6dd2e959f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if736152a29a6eb13(l, lid0, live, x0);
	x3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `wv_xknown`.
pub(super) unsafe fn if969683c1ea54330(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = ia1359a0fdae0f49b(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<2> = lo(x3);
	let t5 = t3 + cat_w(t4, Z2);
	x4 = lda_u32(t5, live);
	let t6 = splat(1u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let t9: R<2>;
		let t10 = bits(&t8);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i4a4c198a407b641c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t9 = regs2(t11);
		} else {
			t9 = i6e86329bec2987ea(l, lid0, t8, x0b, x0i, x2);
		}
		let t14 = splat(4294967295u32);
		let t15 = cne_r(t9, t14);
		res = bsl_r(t8, t15, res);
		live = live & !t8;
	}
	if any(&live) {
		let t16 = splat(2u32);
		let t17 = ceq_r(x4, t16);
		let t18 = live & t17;
		let mut t19: R<2> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t1);
			let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
			let t22 = splat(4u32);
			let t23 = x3 + t22;
			let t24: R<2> = lo(t23);
			let t25 = t21 + cat_w(t24, Z2);
			let t26 = lda_u32(t25, t18);
			let t27 = splat(255u32);
			let t28 = t26 & t27;
			let t29 = ix_on(t18, t1);
			let t30 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t29, 120);
			let t31 = ceq_r(t28, t30);
			t19 = bsl_r(t18, t31, t19);
		}
		let t32 = live & t19;
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		if any(&live) {
			let t34 = ix_on(live, t1);
			let t35 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t34, 120);
			let t36: R<2>;
			let t37 = bits(&live);
			if t37.count_ones() <= 2 {
				let t38 = words4(t35);
				let t39 = words2(x3);
				let mut t40 = [0u32; 8];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j]);
					t40[j] = if t42 { u32::MAX } else { 0 };
				}
				t36 = regs2(t40);
			} else {
				t36 = i6fc59f1b4ef46230(l, lid0, live, t35, x3);
			}
			res = bsl_r(live, t36, res);
			live = live & !live;
		}
	}
	res
}

/// `fx_capped`.
pub(super) unsafe fn if99e63e9e76a5f25(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t1, 120);
	let t3 = splat(4u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t7, 120);
		let t9 = splat(1u32);
		let t10 = ceq_r(t8, t9);
		t6 = bsl_r(t5, t10, t6);
	}
	res = t6;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if9b3239d1158117a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i04d158e96a8c9d45(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ic82fd22c545d7b01(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i28cd41d04e698da9(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `ch_fn_pattern`.
pub(super) unsafe fn if9e40429946b9128(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x11, mut x13] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t1 = Z2;
	let t2 = ceq_r(x2, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, t0, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x6 = x2 - t4;
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words2(x6);
			let mut t10 = [0u32; 8];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ib4c8d2acbdf48122(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64, t9[j]);
				t10[j] = t12;
			}
			t5 = regs2(t10);
		} else {
			t5 = i7f63e335f9dd0305(l, lid0, live, x0, x1, x6);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t5, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		let t13 = ceq_r((*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0], t0);
		let t14 = live & t13;
		{
			res = bsl_r(t14, t0, res);
			live = live & !t14;
		}
		if any(&live) {
			let t15: R<2>;
			let t16 = bits(&live);
			if t16.count_ones() <= 2 {
				let t17 = words4(x0);
				let t18 = words2((*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
				let mut t19 = [0u32; 8];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = ie4851592b68287c0(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
					t19[j] = if t21 { u32::MAX } else { 0 };
				}
				t15 = regs2(t19);
			} else {
				t15 = i7a2a502e4940f35d(l, lid0, live, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
			}
			x7 = t15;
			let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vreinterpretq_s32_u32(vandq_u32(x6[r], vdupq_n_u32(31))))));
			x8 = t22 - t4;
			x9 = t1;
			x10 = 0u32;
			let mut t23 = live;
			loop {
				let t24 = splat(x10);
				let t25 = clt_r(t24, x6);
				t23 = t23 & t25;
				if !any(&t23) { break; }
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((x10 & 31) as i32)))));
				let t27 = t26 & t4;
				let t28 = cne_r(t27, t1);
				let t29 = t23 & t28;
				{
					let t30: R<2>;
					let t31 = bits(&t29);
					if t31.count_ones() <= 2 {
						let t32 = words2(x7);
						let mut t33 = [0u32; 8];
						let mut t34 = t31;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), x10, t32[j] != 0);
							t33[j] = t35;
						}
						t30 = regs2(t33);
					} else {
						let t36 = splat(x10);
						t30 = if076ab38a54b64c7(l, lid0, t29, t36, x7);
					}
					let t37: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vreinterpretq_s32_u32(vandq_u32(t30[r], vdupq_n_u32(31))))));
					let t38 = x9 | t37;
					x9 = bsl_r(t29, t38, x9);
				}
				let t39 = t23 & live;
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41 = x4 & x8;
			let t42 = cne_r(t41, t1);
			let t43 = live & t42;
			{
				res = bsl_r(t43, t0, res);
				live = live & !t43;
			}
			if any(&live) {
				let t44 = x9 & x8;
				let t45 = ceq_r(t44, x8);
				let t46 = live & t45;
				{
					res = bsl_r(t46, t1, res);
					live = live & !t46;
				}
				if any(&live) {
					let t47 = !x9;
					x11 = x8 & t47;
					let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x6[r], vdupq_n_u32(31)))))));
					let t49 = t48 & t4;
					let t50 = ceq_r(t49, t1);
					let t51 = x11 - t4;
					let t52 = x11 & t51;
					let t53 = cne_r(t52, t1);
					let t54 = t50 | t53;
					let t55 = live & t54;
					{
						res = bsl_r(t55, t0, res);
						live = live & !t55;
					}
					if any(&live) {
						x12 = 1u32;
						let mut t56 = live;
						loop {
							let t57 = splat(if x12 < 3u32 { u32::MAX } else { 0 });
							t56 = t56 & t57;
							if !any(&t56) { break; }
							let t58: R<2>;
							let t59 = bits(&t56);
							if t59.count_ones() <= 2 {
								let t60 = words4(x0);
								let t61 = words2((*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
								let mut t62 = [0u32; 8];
								let mut t63 = t59;
								while t63 != 0 {
									let j = t63.trailing_zeros() as usize;
									t63 &= t63 - 1;
									let t64 = i657de812c9cb1233(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], 1u32.wrapping_add(x12));
									t62[j] = t64;
								}
								t58 = regs2(t62);
							} else {
								let t65 = splat(1u32.wrapping_add(x12));
								t58 = i0cdd3a9a31abbbbb(l, lid0, t56, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0], t65);
							}
							x13 = t58;
							let t66 = cne_r(x13, t1);
							let t67 = splat(15u32);
							let t68 = x13 & t67;
							let t69 = x9 & x8;
							let t70 = ceq_r(t68, t69);
							let t71 = t66 & t70;
							let t72: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))));
							let t73 = t72 & t67;
							let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vreinterpretq_s32_u32(vandq_u32(t73[r], vdupq_n_u32(31))))));
							let t75 = ceq_r(x11, t74);
							let t76 = t71 & t75;
							let t77 = t56 & t76;
							{
								let t78 = splat(x12);
								res = bsl_r(t77, t78, res);
								live = live & !t77;
							}
							let t79 = t56 & live;
							let t80 = x12;
							x12 = x12.wrapping_add(1u32);
							t56 = t56 & live;
						}
						if any(&live) {
							res = bsl_r(live, t0, res);
							live = live & !live;
						}
					}
				}
			}
		}
	}
	res
}

/// `sk_sat_mul`.
pub(super) unsafe fn ifa48334e9f5ddb03(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	x2 = shr64(x0, 32u64 as u32);
	let t0 = splat(4294967295u32);
	let t1 = lo(x0) & t0;
	x3 = cat_w(lo(t1), Z2);
	x4 = shr64(x1, 32u64 as u32);
	let t2 = lo(x1) & t0;
	x5 = cat_w(lo(t2), Z2);
	let t3 = ne64(x2, splat64(0u64));
	let t4 = ne64(x4, splat64(0u64));
	let t5 = t3 & t4;
	let t6 = live & t5;
	{
		let t7 = splat64(18446744073709551615u64);
		res = bsl_w(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = x2 * x5;
		let t9 = x3 * x4;
		x6 = t8 + t9;
		let t10 = lt64(splat64(4294967295u64), x6);
		let t11 = live & t10;
		{
			let t12 = splat64(18446744073709551615u64);
			res = bsl_w(t11, t12, res);
			live = live & !t11;
		}
		if any(&live) {
			x7 = x3 * x5;
			let t13 = shl64(x6, 32u64 as u32);
			x8 = x7 + t13;
			let t14 = lt64(x8, x7);
			let mut t15 = Z4;
			let t16 = live & t14;
			let t17 = live & !t14;
			{
				let t18 = splat64(18446744073709551615u64);
				t15 = bsl_w(t16, t18, t15);
			}
			{
				t15 = bsl_w(t17, x8, t15);
			}
			res = bsl_w(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_label_add`.
pub(super) unsafe fn ifa49ba47416eaa35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i19fcaa672e9c3893(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if1e07663626b592f(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `own_live`.
pub(super) unsafe fn ifa7671f4e731d03a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib1e2701c2bff8491(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ic82fd22c545d7b01(l, lid0, t4, x0, x6);
			let t7 = i33345a86d4d350b1(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `plan_lines_fold_items_n`.
#[inline]
pub(super) unsafe fn ifa8118d9fab40c17(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `src_written`.
pub(super) unsafe fn ifa83f7d732412d41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: bool = false;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = a0;
	x2 = 1i32 != 0;
	x3 = 0u32;
	loop {
		if !(x3 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x4 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x3);
		let mut t0: bool = x2;
		if t0 {
			let mut t1: bool = x4 == 8u32;
			if !t1 {
				t1 = x4 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x4 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x4 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x2 = t0;
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	x5 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	x6 = 0i32 != 0;
	x7 = 0u32;
	loop {
		if !(x7 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x6;
		if !t5 {
			let t6 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x7);
			t5 = t6 == 32u32;
		}
		x6 = t5;
		let t7 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t8: bool = x2;
	if t8 {
		t8 = x5 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x5 == 2u32;
		if t10 {
			t10 = x6;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		t11 = (x1.wrapping_add(0usize) as *const u32).read_unaligned() <= 16u32;
	}
	res = t11;
	return res;
}

/// `src_item`.
pub(super) unsafe fn ifaa5b667fd283aa0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 192);
	let t5 = ic82fd22c545d7b01(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = t7 & !t21;
		let mut t23: R<2> = t21;
		if any(&t22) {
			let t24 = ix_on(t22, t0);
			let t25 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t24, 192);
			let t26 = splat(x5.wrapping_add(1u32));
			let t27 = ceq_r(t26, t25);
			t23 = bsl_r(t22, t27, t23);
		}
		let t28 = t7 & t23;
		if any(&t28) {
			let t29 = cge_r(x1, x6);
			(*x3) = bsl_r(t28, t29, *x3);
			let mut t30 = Z2;
			let t31 = t28 & (*x3);
			let t32 = t28 & !(*x3);
			if any(&t31) {
				let t33 = ix_on(t31, t9);
				let t34 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t31, t9);
				let t36 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 80);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = words4(t36);
					let mut t40 = [0u32; 8];
					let mut t41 = t38;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8);
						t40[j] = t42;
					}
					t37 = regs2(t40);
				} else {
					t37 = ied1a1717c6a5b3c8(l, lid0, t31, t36);
				}
				let t43 = t37 + x1;
				let t44 = t43 - x6;
				let t45: R<4>;
				let t46 = bits(&t31);
				if t46.count_ones() <= 2 {
					let t47 = words4(t34);
					let t48 = words2(t44);
					let mut t49 = [0u32; 16];
					let mut t50 = t46;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j], 1u32);
						t49[j] = vgetq_lane_u32::<0>(t51[0]);
						t49[8 + j] = vgetq_lane_u32::<0>(t51[2]);
					}
					t45 = regs4(t49);
				} else {
					let t52 = splat(1u32);
					t45 = iafb2cfadabd7f763(l, lid0, t31, t34, t44, t52);
				}
				let t53: R<2> = lo(t45);
				t30 = bsl_r(t31, t53, t30);
			}
			if any(&t32) {
				let t54 = ix_on(t32, t9);
				let t55 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t54, 80);
				let t56 = t55 + x1;
				t30 = bsl_r(t32, t56, t30);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t28, t30, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t57 = words2(t28);
			for j in 0..8 { if t57[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t28;
		}
		let t58 = t7 & live;
		if any(&t58) {
			let t59 = x6 + x7;
			x1 = x1 - t59;
			let t60 = ix_on(t58, t0);
			let t61 = ld_u64(x0b as *const u8, t60, 192);
			let t62 = ix_on(t58, t9);
			let t63 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t62, 80);
			let t64 = ic82fd22c545d7b01(l, lid0, t58, t61, t63);
			let t65 = words2(t58);
			for j in 0..8 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t66 = t7 & live;
		let t67 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `ch_single`.
pub(super) unsafe fn ifaaddb657c01ec76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>, x3: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z2; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = i0394297a2d3236d8(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x10, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let mut t4 = Z2;
		x7 = i1402d12c24b15e5d(l, lid0, t1, x0, x10);
		x8 = ic73746ec1e691f71(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = i6fd4fd02b9903dc0(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<2>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as i64);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat64(x1 as usize as u64);
			t9 = i8b09ae887d7f6382(l, lid0, t1, t15, t8);
		}
		let t16 = t1 & t9;
		if any(&t16) {
			t4 = t4 | t16;
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t4[r])));
		if any(&t17) {
			let t18 = splat(5u32);
			let t19 = i6fd4fd02b9903dc0(l, lid0, t17, t5, t6, x10, t18);
			let t20 = i0fef4c6c6236848c(l, lid0, t17, x0, x2, x3, x7, x8);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words4(t19);
				let t24 = words2(t20);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64, t24[j]);
					t25[j] = t27;
				}
				t21 = regs2(t25);
			} else {
				let t28 = splat64(x1 as usize as u64);
				t21 = iec951196566f6949(l, lid0, t17, t28, t19, t20);
			}
			let t29 = ceq_r(t21, t2);
			let t30 = t17 & t29;
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t4[r])));
			if any(&t32) {
				x11 = i6b9055e007f22be3(l, lid0, t32, x0, x2, x3, x7, x8, t0);
				let t33 = ceq_r(x11, t2);
				let t34 = t32 & t33;
				{
					let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t34, t35, res);
					live = live & !t34;
				}
				let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t4[r])));
				if any(&t36) {
					let t37 = cat_w(lo(x11), Z2);
					let t38 = idda650566f6ef327(l, lid0, t36, x0, x2, t37, &mut x12);
					let t39 = splat(1u32);
					let t40 = cne_r(t38, t39);
					let t41 = t36 & t40;
					{
						let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t41, t42, res);
						live = live & !t41;
					}
					let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t36[r], live[r]), t4[r])));
					if any(&t43) {
						let t44 = ne64(x9, x12);
						let t45 = x6 & t44;
						let t46 = t43 & t45;
						{
							let t47 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t46, t47, res);
							live = live & !t46;
						}
						let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t43[r], live[r]), t4[r])));
						if any(&t48) {
							let t49 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = bsl_r(t48, t49, x4);
							let t50 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = bsl_r(t48, t50, x6);
							x9 = bsl_w(t48, x12, x9);
						}
					}
				}
			}
		}
		let t51 = t1 & live;
		let t52 = i0394297a2d3236d8(l, lid0, t51, x0, x2, x3, x5, x7, x8);
		x10 = bsl_r(t51, t52, x10);
		t1 = t1 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `st_view`.
#[inline]
pub(super) unsafe fn ifb066e14d7cc12e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `entry_col`.
pub(super) unsafe fn ifb0d6a70d95b3f3a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2 = t1 * x1;
	let t3: R<2> = lo(t2);
	let t4 = t0 + cat_w(t3, Z2);
	res = lda_u16(t4, live);
	return res;
}

/// `one_level`.
pub(super) unsafe fn ifb2e1012eac5fd6e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
	let mut x9 = [[0u8; 200]; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z2; 8];
	let [mut x7, mut x11] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = t0 - t1;
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t4 + cat_w(t9, Z2);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 48);
	x7 = i7e57535812a06708(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z2;
		let t17 = cgt_r(x5, t16);
		let t18 = t15 & t17;
		let mut t19: R<2> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24 = x5 - t1;
			let t25 = splat(4u32);
			let t26 = t25 * t24;
			let t27 = t23 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t21 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, t18);
			let t31 = i29ace69b467b92a3(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = bsl_r(t18, t31, t19);
		}
		t15 = t15 & t19;
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = x5 + t15;
	}
	let mut t33 = live;
	loop {
		let t34: R<2>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i09079509f58307b1(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = regs2(t36);
		} else {
			t34 = i64061235876550ca(l, lid0, t33, x1b, x1i);
		}
		let t39 = clt_r(x6, t34);
		let t40 = t33 & t39;
		let mut t41: R<2> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47 = t46 * x6;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t40);
			let t52 = i29ace69b467b92a3(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = bsl_r(t40, t52, t41);
		}
		t33 = t33 & t41;
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = x6 - t33;
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55 = clt_r(x8, x6);
		t54 = t54 & t55;
		if !any(&t54) { break; }
		let t56 = cne_r(x8, t11);
		let t57 = t54 & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t2);
			let t60 = ld_u64(x1b as *const u8, t59, 64);
			let t61 = ix_on(t57, t2);
			let t62 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t61, 64);
			let t63 = splat(4u32);
			let t64 = t63 * x8;
			let t65 = t62 + t64;
			let t66: R<2> = lo(t65);
			let t67 = t60 + cat_w(t66, Z2);
			let t68 = lda_u32(t67, t57);
			let t69 = ceq_r(t68, t1);
			t58 = bsl_r(t57, t69, t58);
		}
		let t70 = t54 & t58;
		{
			let t71 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t70, t71, res);
			live = live & !t70;
		}
		let t72 = t54 & live;
		let t73 = x8 + t1;
		let t74 = x8;
		x8 = t73;
		t54 = t54 & live;
	}
	if any(&live) {
		let t75 = ix_on(live, t12);
		let t76 = ld_u64(x0b as *const u8, t75, 48);
		let t77 = ix_on(live, t12);
		let t78 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t77, 48);
		let t79 = ix_on(live, t12);
		let t80 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t79, 48);
		let t81 = icb6a1a6b7f22f2eb(l, lid0, live, t76, t78, t80, x4, x7, x3);
		let t82 = words2(live);
		for j in 0..8 { if t82[j] != 0 { core::ptr::copy(((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		x10 = ia1e5bde1aff41bb7(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t83 = live;
		loop {
			let t84 = splat(4294967295u32);
			let t85 = cne_r(x10, t84);
			t83 = t83 & t85;
			if !any(&t83) { break; }
			let t86 = ix_on(t83, t12);
			let t87 = ld_u64(x0b as *const u8, t86, 48);
			let t88 = ix_on(t83, t12);
			let t89 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t88, 48);
			x11 = i6fd4fd02b9903dc0(l, lid0, t83, t87, t89, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t90 = t83;
			loop {
				let t91 = clt_r(x13, x6);
				let t92 = !x12;
				let t93 = t91 & t92;
				t90 = t90 & t93;
				if !any(&t90) { break; }
				let t94 = ix_on(t90, t2);
				let t95 = ld_u64(x1b as *const u8, t94, 64);
				let t96 = ix_on(t90, t2);
				let t97 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t96, 64);
				let t98 = splat(4u32);
				let t99 = t98 * x13;
				let t100 = t97 + t99;
				let t101: R<2> = lo(t100);
				let t102 = t95 + cat_w(t101, Z2);
				let t103 = lda_u32(t102, t90);
				let t104 = cne_r(t103, t1);
				let t105 = t90 & t104;
				let mut t106: R<2> = t104;
				if any(&t105) {
					let t107 = ix_on(t105, t2);
					let t108 = ld_u64(x1b as *const u8, t107, 64);
					let t109 = ix_on(t105, t2);
					let t110 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t109, 64);
					let t111 = t98 * x13;
					let t112 = t110 + t111;
					let t113: R<2> = lo(t112);
					let t114 = t108 + cat_w(t113, Z2);
					let t115 = lda_u32(t114, t105);
					let t116 = i11ada322d8ad9d5c(l, lid0, t105, x0b, x0i, t115, x3);
					let t117 = eq64(t116, x11);
					t106 = bsl_r(t105, t117, t106);
				}
				x12 = bsl_r(t90, t106, x12);
				let t118 = t90 & live;
				let t119 = x13;
				x13 = x13 - t118;
			}
			let t120 = !x12;
			let t121 = t83 & t120;
			{
				let t122 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t121, t122, res);
				live = live & !t121;
			}
			let t123 = t83 & live;
			x10 = ia1e5bde1aff41bb7(l, lid0, t123, x9.as_mut_ptr() as *const u8, 0u32);
			t83 = t83 & live;
		}
		if any(&live) {
			let t124 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t124, res);
			live = live & !live;
		}
	}
	res
}

/// `uglycl_gate_run_items_inner`.
pub(super) unsafe fn ifb5469049bfd0151(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i8c42ab8d187c551f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8c42ab8d187c551f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `runs_net`.
#[inline]
pub(super) unsafe fn ifb57c48b9450edad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = i324276ec227befc0(l, lid0, live, x0, t0);
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn ifb775c7899067a58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i6480e056465cad7e(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i6480e056465cad7e(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn ifba2ebb051417312(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9b8a89e6882b2313(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_ixmarks`.
pub(super) unsafe fn ifbcaff300286d894(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t18 = x3 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t16 + cat_w(t19, Z2);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26 = t25 * x8;
			let t27 = t24 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t22 + cat_w(t28, Z2);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31 = x7 + t30;
			let t32 = splat64(x0 as usize as u64);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t32, t31, 4u32);
			let t34: R<2> = lo(x9);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 312);
			let t37 = splat(1u32);
			let t38 = t36 - t37;
			let t39 = t34 & t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t33 + t41;
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<2> = lo(t44);
			let t46 = splat(!1u32);
			x11 = t45 & t46;
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z2;
			loop {
				let t49 = cgt_r(x12, x10);
				let t50 = x12 + t25;
				let t51 = cgt_r(t50, x6);
				let t52 = t49 & t51;
				t47 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t47[r], t48[r]), t52[r])));
				if !any(&t47) { break; }
				let mut t53 = Z2;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 312);
				let t58 = x5 * t57;
				let t59 = t58 + x12;
				let t60 = t59 - t37;
				let t61 = t40 * t60;
				let t62 = x3 + t61;
				let t63: R<2> = lo(t62);
				let t64 = t55 + cat_w(t63, Z2);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69 = t25 * x13;
				let t70 = t68 + t69;
				let t71: R<2> = lo(t70);
				let t72 = t66 + cat_w(t71, Z2);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<2> = lo(t74);
				let t76 = splat(!1u32);
				let t77 = t75 & t76;
				let t78 = cne_r(t77, x11);
				let t79 = t47 & t78;
				if any(&t79) {
					t53 = t53 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t48[r]), t53[r])));
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 312);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t83x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(4 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<2> = R([vld1q_u32(t83x.as_ptr().add(0)), vld1q_u32(t83x.as_ptr().add(4))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 312);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t87x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(4 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<2> = R([vld1q_u32(t87x.as_ptr().add(0)), vld1q_u32(t87x.as_ptr().add(4))]);
					let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t95: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
					let t104: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = i5e1441da4a381b51(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109 = t80 & t108;
					if any(&t109) {
						let t110 = splat(48u32);
						let t111 = x7 + t110;
						let t112: R<2>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = words2(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = regs2(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i1c43e472eaa43ec5(l, lid0, t109, t118, t111, 4u32);
						}
						let t119 = t40 * x6;
						let t120 = t112 + t119;
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123 = t122 | t37;
						let t124 = words2(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = t48 | t80;
				}
				let t125: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t48[r])));
				let t126 = x12;
				x12 = x12 + t125;
			}
		}
	}
}

/// `delta_work`.
pub(super) unsafe fn ifbde9d973cc876c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = live & t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
		let t10 = splat(4294967295u32);
		let t11 = ceq_r(t9, t10);
		t8 = bsl_r(t7, t11, t8);
	}
	let mut t12 = Z4;
	let t13 = live & t8;
	let t14 = live & !t8;
	{
		let t15 = x2 + splat64(16u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		let t18 = t17 + splat64(320u64);
		t12 = bsl_w(t13, t18, t12);
	}
	{
		let t19 = splat64(0u64);
		t12 = bsl_w(t14, t19, t12);
	}
	res = t12;
	return res;
}

/// `sk_page_remove`.
pub(super) unsafe fn ifbf9035fa4b2c381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z4;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_w(t10, x2_w, t9);
		}
		{
			t9 = bsl_w(t11, x4, t9);
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = words4(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z2;
			let t24 = words2(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<2> = lo(x2_w);
			let t26 = t23 - t25;
			let t27 = words2(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z2;
			let t31 = words2(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z2;
			let t33 = ceq_r(t30, t32);
			let t34 = live & t33;
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `probe_cmp`.
pub(super) unsafe fn ifc126db09d5a6d0f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = i28cd41d04e698da9(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `wv_px_chain`.
pub(super) unsafe fn ifc2dc792248371e5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = id0261111f972eda2(l, lid0, live, x0, 520u32, x1);
	} else {
		t0 = id0261111f972eda2(l, lid0, live, x0, 528u32, x1.wrapping_sub(x2));
	}
	res = t0;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ifc56bd0ba8570b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn ifc61fb0af1d64c15(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i9df818d002f3de21(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(44u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z2;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = x20 + t19;
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x23 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24 = clt_r(t22, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = iec229073dafd6695(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = regs2(t28);
			} else {
				t26 = i741d2d3e57ad0b95(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = bsl_r(t24, t26, t25);
		}
		x26 = t25;
		let mut t31 = Z2;
		let t32 = !x26;
		{
			let t33 = splat(1u32);
			t31 = bsl_r(x26, t33, t31);
		}
		{
			t31 = bsl_r(t32, t18, t31);
		}
		let t34 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<2>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = i70452d9e111f4238(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9df818d002f3de21(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = regs2(t44);
			} else {
				let t47 = i9df818d002f3de21(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(36u32);
			let t49 = t48 * t42;
			let t50 = t36 + t49;
			let t51 = x20 + x27_0;
			let t52 = splat(2u32);
			let t53 = t52 * t51;
			let t54 = t53 + t18;
			let t55 = splat(4u32);
			let t56 = t55 * t54;
			let t57 = t50 + t56;
			let t58 = splat(x13);
			let t59 = words2(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<2>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				let t65 = i70452d9e111f4238(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<2>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i9df818d002f3de21(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = regs2(t68);
			} else {
				let t71 = i9df818d002f3de21(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72 = t48 * t66;
			let t73 = t60 + t72;
			let t74 = x20 + x27_0;
			let t75 = t52 * t74;
			let t76 = splat(1u32);
			let t77 = t75 + t76;
			let t78 = t55 * t77;
			let t79 = t73 + t78;
			let t80 = words2(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

