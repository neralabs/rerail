//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `drop_part`.
#[inline(never)]
pub(super) unsafe fn i9dcd96f521737f1e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: i32) -> [uint32x4_t; 8] {
	let mut x6: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x7: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [[Z; 8]; 5];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x8 = [Z; 8];
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (x1))) { break; }
		let t0 = i9d039c127b6dd208(l, lid0, live, (x0b).wrapping_add(((((x9) as u64)).wrapping_mul(64u64)) as usize), x0i, x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = ((((x9) as u64)).wrapping_mul(4u64)) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = ((((x9) as u64)).wrapping_mul(4u64)) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = (x9).wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = and_r(t7, t8);
		if !(any(&t7)) { break; }
		let mut t9 = [Z; 8];
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x12) < (x1))) { break; }
			let t11 = ((((x12) as u64)).wrapping_mul(4u64)) as usize / 4;
			let t12 = ((((x12) as u64)).wrapping_mul(4u64)) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = and_r(t7, t13);
			let mut t15: [uint32x4_t; 8] = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = bic_r(t14, t16);
				let mut t18: [uint32x4_t; 8] = t16;
				if any(&t17) {
					let t19 = ((((x12) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t20 = iota(x0i);
					let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160)));
					let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160)));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = add64(splat64(((x0b) as usize as u64)), t23);
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
					let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
					let t28 = cat_w(t26, t27);
					let t29 = add64(t25, t28);
					let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 32] = words8(t17);
					let t34: [u32; 32] = core::array::from_fn(|j| if t33[j] != 0 { let e = words8(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs8(core::array::from_fn(|j| *((x6).as_ptr() as *const u32).add(t34[j] as usize * 32 + j)));
					let t36 = i4f2153f778ab087e(l, lid0, t17, (x0b).wrapping_add(((((x12) as u64)).wrapping_mul(64u64)) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = and_r(t7, t15);
			{
				let t38 = splat(x12);
				x11 = bsl_r(t37, t38, x11);
			}
			let t39 = x12;
			x12 = (x12).wrapping_add(1u32);
		}
		let t40 = ceq_r(x11, t10);
		let t41 = and_r(t7, t40);
		{
			res = bsl_r(t41, x8, res);
			live = bic_r(live, t41);
		}
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r]));
		if any(&t42) {
			let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 32] = words8(t42);
			let t47: [u32; 32] = core::array::from_fn(|j| if t46[j] != 0 { let e = words8(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs8(core::array::from_fn(|j| *((x6).as_ptr() as *const u32).add(t47[j] as usize * 32 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = add_r(t48, t50);
			let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 32] = words8(t42);
			let t56: [u32; 32] = core::array::from_fn(|j| if t55[j] != 0 { let e = words8(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 32] = words8(t42);
			let t58 = words8(t51);
			for j in 0..32 { if t57[j] != 0 { for h in 0..1 { *((x6).as_mut_ptr() as *mut u32).add(t56[j] as usize * 32 + h * 32 + j) = t58[h * 32 + j]; } } }
			x13 = t49;
			let t59 = i4a2c8c4eb678ec39(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = and_r(t42, t59);
			if any(&t60) {
				t9 = orr_r(t9, t60);
			}
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r]));
			if any(&t61) {
				let t62 = ne64(x3, splat64(0u64));
				let t63 = and_r(t62, t61);
				if any(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						// Lanes part: each its own rounds.
						let t65 = iota(x0i);
						let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t68 = cat_w(lo(t66), lo(t67));
						let t69 = add64(splat64(((x0b) as usize as u64)), t68);
						let t70 = cat_w(lo(t69), hi(t69));
						let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t73 = cat_w(t71, t72);
						let t74 = add64(t70, t73);
						let t75 = add64(t74, splat64(44u64));
						let t76 = lda_u32(t75, t64);
						let t77 = splat(x14);
						let t78 = clt_r(t77, t76);
						t64 = and_r(t64, t78);
						if !(any(&t64)) { break; }
						let t79 = add_r(x4, x8);
						let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = add64(splat64(((x0b) as usize as u64)), t82);
						let t84 = cat_w(lo(t83), hi(t83));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t87 = cat_w(t85, t86);
						let t88 = add64(t84, t87);
						let t89 = splat(x14);
						let t90 = i0dcb86beb88d3dd7(l, lid0, t64, t88, x13, t89);
						i7849c5cca2f2af3c(l, lid0, t64, x3, t79, x14, t90);
						let t91 = and_r(t64, live);
						let t92 = x14;
						x14 = (x14).wrapping_add(1u32);
					}
					let t93 = add_r(x4, x8);
					let t94 = splat(((x5) as u32));
					i8354c0011105e940(l, lid0, t61, x3, t93, t94);
				}
				let t95 = x8;
				x8 = sub_r(x8, t61);
			}
		}
		let t96 = and_r(t7, live);
		t7 = and_r(t7, live);
	}
	res
}

/// `merge_xpasses_again_inner`.
#[inline(never)]
pub(super) unsafe fn i9e65e71a686ed195(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			't0: {
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t1 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t2 = splat64(((x9) as usize as u64));
					t1 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t2);
				}
				if any(&t1) {
					let t3 = [Z; 8];
					ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
					break 't0;
				}
				let t4: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t5: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t6: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t7: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = i9ac0a70e086980c9(l, lid0, splat(u32::MAX), arg0, t4, t5, x3, t6, t7);
				let mut t8 = [Z; 8];
				let t9 = mvn_r(x10);
				{
					let t10 = splat(1u32);
					t8 = bsl_r(x10, t10, t8);
				}
				{
					let t11 = [Z; 8];
					t8 = bsl_r(t9, t11, t8);
				}
				(x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t8[7]));
				if any(&x10) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t12 = [Z; 8];
				let t13 = mvn_r(x10);
				if any(&x10) {
					let t14: [uint32x4_t; 8];
					let t15 = bits(&x10);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 32];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t22 = i20861abbe526db76(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = vgetq_lane_u32::<0>(t22[0]);
						}
						t14 = regs8(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t14 = i20861abbe526db76(l, lid0, x10, arg0, t23, t24, x3, t25, t26);
					}
					t12 = bsl_r(x10, t14, t12);
				}
				{
					let t27 = [Z; 8];
					t12 = bsl_r(t13, t27, t12);
				}
				ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t12);
			}
			let t28 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let mut t29 = live;
		loop {
			// Lanes part: each its own rounds.
			let t30 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
			t29 = and_r(t29, t30);
			if !(any(&t29)) { break; }
			let mut t31 = [Z; 8];
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t32 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
			if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
				let t33 = splat64(((x9) as usize as u64));
				t32 = i1a84ecdfbff114bd(l, lid0, t29, t33);
			}
			let t34 = and_r(t32, t29);
			if any(&t34) {
				let t35 = [Z; 8];
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t35);
				t31 = orr_r(t31, t29);
			}
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t31[r]));
			if any(&t36) {
				let t37: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t38: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t39: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t40: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = i9ac0a70e086980c9(l, lid0, t29, arg0, t37, t38, x3, t39, t40);
				let mut t41 = [Z; 8];
				let t42 = and_r(t29, x10);
				let t43 = bic_r(t29, x10);
				{
					let t44 = splat(1u32);
					t41 = bsl_r(t42, t44, t41);
				}
				{
					let t45 = [Z; 8];
					t41 = bsl_r(t43, t45, t41);
				}
				let t46 = bits(&t29);
				if t46 != 0 {
				    let j = 31 - t46.leading_zeros() as usize;
				    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t41)[j]);
				}
				let t47 = and_r(x10, t29);
				if any(&t47) {
					if any(&t29) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
				}
				let mut t48 = [Z; 8];
				let t49 = and_r(t29, x10);
				let t50 = bic_r(t29, x10);
				if any(&t49) {
					let t51: [uint32x4_t; 8];
					let t52 = bits(&t49);
					if t52.count_ones() <= 2 {
						let mut t53 = [0u32; 32];
						let mut t54 = t52;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t56: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t57: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t58: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t59 = i20861abbe526db76(l, lid0, splat(u32::MAX), arg0, t55, t56, x3, t57, t58);
							t53[j] = vgetq_lane_u32::<0>(t59[0]);
						}
						t51 = regs8(t53);
					} else {
						let t60: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t61: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t62: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t63: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t51 = i20861abbe526db76(l, lid0, t49, arg0, t60, t61, x3, t62, t63);
					}
					t48 = bsl_r(t49, t51, t48);
				}
				{
					let t64 = [Z; 8];
					t48 = bsl_r(t50, t64, t48);
				}
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t48);
			}
			let t65 = and_r(t29, live);
			let t66 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t67 = iota(gid0);
		let t68 = [Z; 8];
		let t69 = cne_r(t67, t68);
		let t70 = and_r(live, t69);
		{
			live = bic_r(live, t70);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t71 = live;
			loop {
				// Lanes part: each its own rounds.
				let t72 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t71 = and_r(t71, t72);
				if !(any(&t71)) { break; }
				let mut t73 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t74 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t75 = splat64(((x9) as usize as u64));
					t74 = i1a84ecdfbff114bd(l, lid0, t71, t75);
				}
				let t76 = and_r(t74, t71);
				if any(&t76) {
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t68);
					t73 = orr_r(t73, t71);
				}
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t71[r], live[r]), t73[r]));
				if any(&t77) {
					let t78: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t79: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t80: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t81: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = i9ac0a70e086980c9(l, lid0, t71, arg0, t78, t79, x3, t80, t81);
					let mut t82 = [Z; 8];
					let t83 = and_r(t71, x10);
					let t84 = bic_r(t71, x10);
					{
						let t85 = splat(1u32);
						t82 = bsl_r(t83, t85, t82);
					}
					{
						t82 = bsl_r(t84, t68, t82);
					}
					let t86 = bits(&t71);
					if t86 != 0 {
					    let j = 31 - t86.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t82)[j]);
					}
					let t87 = and_r(x10, t71);
					if any(&t87) {
						if any(&t71) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t88 = [Z; 8];
					let t89 = and_r(t71, x10);
					let t90 = bic_r(t71, x10);
					if any(&t89) {
						let t91: [uint32x4_t; 8];
						let t92 = bits(&t89);
						if t92.count_ones() <= 2 {
							let mut t93 = [0u32; 32];
							let mut t94 = t92;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t96: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t97: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t98: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t99 = i20861abbe526db76(l, lid0, splat(u32::MAX), arg0, t95, t96, x3, t97, t98);
								t93[j] = vgetq_lane_u32::<0>(t99[0]);
							}
							t91 = regs8(t93);
						} else {
							let t100: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t101: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t102: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t103: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t91 = i20861abbe526db76(l, lid0, t89, arg0, t100, t101, x3, t102, t103);
						}
						t88 = bsl_r(t89, t91, t88);
					}
					{
						t88 = bsl_r(t90, t68, t88);
					}
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t88);
				}
				let t104 = and_r(t71, live);
				let t105 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_length`.
#[inline(always)]
pub(super) unsafe fn i9f2e45cf719ae955(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i1e66e9afe86b634c(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn i9f3906586a6ce524(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = i29ccc38ffc3baeff(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = i6521578ba54439a8(l, lid0, t0, x0, x6);
		let t3 = i3ccc428766c0a165(l, lid0, t0, (t2.as_ptr() as *const u8), 0u32, x5, x4);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t8, 64);
		}
		let t9 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_tg_exclusive_sum_u64`.
#[inline(never)]
pub(super) unsafe fn i9fb54c49e63e76b8(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 32] {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x7, mut x9, mut x10, mut x14_0] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	let t0 = iota(x1);
	x4 = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x5 = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		x9 = iadf79724ebd4bb05(l, lid0, x7, x8);
		let t1 = splat(x8);
		let t2 = cge_r(x4, t1);
		{
			let t3 = add64(x7, x9);
			x7 = bsl_w(t2, t3, x7);
		}
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	let t4 = splat(31u32);
	let t5 = ceq_r(x4, t4);
	{
		let t6: [uint32x4_t; 8] = lo(x7);
		let t7 = splat(2u32);
		let t8 = mul_r(t7, x5);
		let t9 = words8(t8);
		stj_u32(t5, t6, |j| (arg8_x3 as *mut u32).add(t9[j] as usize) as *mut u8);
		let t10 = shr64(x7, ((32u64) as u32));
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = mul_r(t7, x5);
		let t13 = splat(1u32);
		let t14 = add_r(t12, t13);
		let t15 = words8(t14);
		stj_u32(t5, t11, |j| (arg8_x3 as *mut u32).add(t15[j] as usize) as *mut u8);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	let t16 = splat64(0u64);
	x10 = t16;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x12) < (x6))) { break; }
		x13 = ((((((arg8_x3.wrapping_add((((((2u32).wrapping_mul(x12)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x3.wrapping_add(((((2u32).wrapping_mul(x12)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t17 = splat(x12);
		let t18 = clt_r(t17, x5);
		let mut t19 = [Z; 16];
		let t20 = mvn_r(t18);
		{
			let t21 = splat64(x13);
			t19 = bsl_w(t18, t21, t19);
		}
		{
			t19 = bsl_w(t20, t16, t19);
		}
		x10 = add64(x10, t19);
		x11 = (x11).wrapping_add(x13);
		let t22 = x12;
		x12 = (x12).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	let t23 = add64(x10, x7);
	x14_0 = sub64(t23, x0);
	x14_8 = x11;
	let mut t24 = [[0u8; 16]; 32];
	let t25 = words16(x14_0);
	for j in 0..32 { (t24[j].as_mut_ptr().add(0) as *mut u64).write_unaligned(((t25[32 + j] as u64) << 32 | t25[j] as u64)); (t24[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..32 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `named_row`.
#[inline(never)]
pub(super) unsafe fn ia0c45fa526d2412c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(24u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32u64 as usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut x4 = [[0u8; 12]; 32];
	let mut x7: [[uint32x4_t; 16]; 4] = [[Z; 16]; 4];
	let mut x9: [[uint32x4_t; 8]; 6] = [[Z; 8]; 6];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
	let t1 = splat(a0);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 12));
	let t4 = splat(a1);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 12));
	let t6 = splat(a2);
	let t7 = words8(t2);
	stj_u32(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 12));
	x5 = [Z; 8];
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (3u32))) { break; }
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (4u32))) { break; }
			let t8 = ix_on(live, t2);
			let t9 = ld_u32(((x4.as_mut_ptr() as *const u8)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t8, 12);
			let t10 = splat(x8);
			let t11 = add_r(t9, t10);
			let t12 = splat64(((arg0) as usize as u64));
			let t13 = splat(((a3) as u32));
			let t14 = i011cb8bff17e8537(l, lid0, live, t12, t13, x2, t11);
			let t15 = ((((x8) as u64)).wrapping_mul(8u64)) as usize / 8;
			x7[t15] = bsl_w(live, t14, x7[t15]);
			let t16 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t17 = ((a4) as u32);
		let t18 = i2b9e0f6a18c3df75(l, lid0, live, arg0, t17, &mut x7, &mut x9);
		let t19 = and_r(live, t18);
		{
			let t20 = splat((1u32).wrapping_shl((x6) as u32));
			let t21 = orr_r(x5, t20);
			x5 = bsl_r(t19, t21, x5);
			let t22 = iota(x3i);
			let t23 = words8(t22);
			stj_u32(t19, x9[0], |j| ((x3b).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t23[j] as usize * 12));
		}
		let t24 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `order_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn ia16552d7fd70316a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			't0: {
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t1 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t2 = splat64(((x9) as usize as u64));
					t1 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t2);
				}
				if any(&t1) {
					let t3 = [Z; 8];
					ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
					break 't0;
				}
				let t4: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t5: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t6: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t7: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = i47c65baa010f8482(l, lid0, splat(u32::MAX), arg0, t4, t5, x3, t6, t7);
				let mut t8 = [Z; 8];
				let t9 = mvn_r(x10);
				{
					let t10 = splat(1u32);
					t8 = bsl_r(x10, t10, t8);
				}
				{
					let t11 = [Z; 8];
					t8 = bsl_r(t9, t11, t8);
				}
				(x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t8[7]));
				if any(&x10) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t12 = [Z; 8];
				let t13 = mvn_r(x10);
				if any(&x10) {
					let t14: [uint32x4_t; 8];
					let t15 = bits(&x10);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 32];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t22 = i27c9e286896222f0(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = vgetq_lane_u32::<0>(t22[0]);
						}
						t14 = regs8(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t14 = i27c9e286896222f0(l, lid0, x10, arg0, t23, t24, x3, t25, t26);
					}
					t12 = bsl_r(x10, t14, t12);
				}
				{
					let t27 = [Z; 8];
					t12 = bsl_r(t13, t27, t12);
				}
				ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t12);
			}
			let t28 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let mut t29 = live;
		loop {
			// Lanes part: each its own rounds.
			let t30 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
			t29 = and_r(t29, t30);
			if !(any(&t29)) { break; }
			let mut t31 = [Z; 8];
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t32 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
			if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
				let t33 = splat64(((x9) as usize as u64));
				t32 = i1a84ecdfbff114bd(l, lid0, t29, t33);
			}
			let t34 = and_r(t32, t29);
			if any(&t34) {
				let t35 = [Z; 8];
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t35);
				t31 = orr_r(t31, t29);
			}
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t31[r]));
			if any(&t36) {
				let t37: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t38: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t39: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t40: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = i47c65baa010f8482(l, lid0, t29, arg0, t37, t38, x3, t39, t40);
				let mut t41 = [Z; 8];
				let t42 = and_r(t29, x10);
				let t43 = bic_r(t29, x10);
				{
					let t44 = splat(1u32);
					t41 = bsl_r(t42, t44, t41);
				}
				{
					let t45 = [Z; 8];
					t41 = bsl_r(t43, t45, t41);
				}
				let t46 = bits(&t29);
				if t46 != 0 {
				    let j = 31 - t46.leading_zeros() as usize;
				    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t41)[j]);
				}
				let t47 = and_r(x10, t29);
				if any(&t47) {
					if any(&t29) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
				}
				let mut t48 = [Z; 8];
				let t49 = and_r(t29, x10);
				let t50 = bic_r(t29, x10);
				if any(&t49) {
					let t51: [uint32x4_t; 8];
					let t52 = bits(&t49);
					if t52.count_ones() <= 2 {
						let mut t53 = [0u32; 32];
						let mut t54 = t52;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t56: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t57: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t58: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t59 = i27c9e286896222f0(l, lid0, splat(u32::MAX), arg0, t55, t56, x3, t57, t58);
							t53[j] = vgetq_lane_u32::<0>(t59[0]);
						}
						t51 = regs8(t53);
					} else {
						let t60: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t61: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t62: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t63: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t51 = i27c9e286896222f0(l, lid0, t49, arg0, t60, t61, x3, t62, t63);
					}
					t48 = bsl_r(t49, t51, t48);
				}
				{
					let t64 = [Z; 8];
					t48 = bsl_r(t50, t64, t48);
				}
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t48);
			}
			let t65 = and_r(t29, live);
			let t66 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t67 = iota(gid0);
		let t68 = [Z; 8];
		let t69 = cne_r(t67, t68);
		let t70 = and_r(live, t69);
		{
			live = bic_r(live, t70);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t71 = live;
			loop {
				// Lanes part: each its own rounds.
				let t72 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t71 = and_r(t71, t72);
				if !(any(&t71)) { break; }
				let mut t73 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t74 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t75 = splat64(((x9) as usize as u64));
					t74 = i1a84ecdfbff114bd(l, lid0, t71, t75);
				}
				let t76 = and_r(t74, t71);
				if any(&t76) {
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t68);
					t73 = orr_r(t73, t71);
				}
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t71[r], live[r]), t73[r]));
				if any(&t77) {
					let t78: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t79: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t80: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t81: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = i47c65baa010f8482(l, lid0, t71, arg0, t78, t79, x3, t80, t81);
					let mut t82 = [Z; 8];
					let t83 = and_r(t71, x10);
					let t84 = bic_r(t71, x10);
					{
						let t85 = splat(1u32);
						t82 = bsl_r(t83, t85, t82);
					}
					{
						t82 = bsl_r(t84, t68, t82);
					}
					let t86 = bits(&t71);
					if t86 != 0 {
					    let j = 31 - t86.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t82)[j]);
					}
					let t87 = and_r(x10, t71);
					if any(&t87) {
						if any(&t71) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t88 = [Z; 8];
					let t89 = and_r(t71, x10);
					let t90 = bic_r(t71, x10);
					if any(&t89) {
						let t91: [uint32x4_t; 8];
						let t92 = bits(&t89);
						if t92.count_ones() <= 2 {
							let mut t93 = [0u32; 32];
							let mut t94 = t92;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t96: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t97: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t98: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t99 = i27c9e286896222f0(l, lid0, splat(u32::MAX), arg0, t95, t96, x3, t97, t98);
								t93[j] = vgetq_lane_u32::<0>(t99[0]);
							}
							t91 = regs8(t93);
						} else {
							let t100: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t101: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t102: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t103: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t91 = i27c9e286896222f0(l, lid0, t89, arg0, t100, t101, x3, t102, t103);
						}
						t88 = bsl_r(t89, t91, t88);
					}
					{
						t88 = bsl_r(t90, t68, t88);
					}
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t88);
				}
				let t104 = and_r(t71, live);
				let t105 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn ia1ddd42752ace4fb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i477d7890511105fa(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i477d7890511105fa(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i477d7890511105fa(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i477d7890511105fa(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `k0_pass_docs_inner`.
#[inline(never)]
pub(super) unsafe fn ia290980c6dd23d1f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [[Z; 8]; 6];
	let [mut x15, mut x16, mut x17] = [[Z; 16]; 3];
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
	let t28 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x15, splat(u32::MAX));
	let t30 = splat64(((arg2) as usize as u64));
	x16 = i0bb623d4d79eb659(l, lid0, splat(u32::MAX), arg0, t30);
	let t31 = addrs_w(x16, splat(u32::MAX));
	let t32 = splat64(((arg0) as usize as u64));
	let t33 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t32, t33);
	let t34 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	let t35 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t36 = splat64(((arg5) as usize as u64));
	let t37 = cat_w(lo(t35), [Z; 8]);
	let t38 = i707615113b2c9f41(l, lid0, splat(u32::MAX), t36, 2u32, t37);
	if !(t38) {
		return;
	}
	let t39 = ceq_r(x13, t0);
	let t40 = iota(x9);
	let t41 = ceq_r(t40, t0);
	let t42 = and_r(t39, t41);
	if any(&t42) {
		let t43 = splat64(((arg0) as usize as u64));
		let t44 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t45 = i335cdf2d5e145d93(l, lid0, t42, t43, t44);
		let t46 = ia2e021fc18694ff3(l, lid0, t42, t45);
		x20 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x20) < (3u32))) { break; }
			let t47 = i5c34085571e1f6ec(l, lid0, t42, x17);
			let t48 = splat(3u32);
			let t49 = sub_r(t47, t48);
			let t50 = splat(x20);
			let t51 = add_r(t49, t50);
			let t52 = i42c2ba695c96a8c0(l, lid0, t42, x17, t51);
			let t53 = i1981fef19e15b130(l, lid0, t42, (t52.as_ptr() as *const u8), 0u32);
			let t54 = iee55da66956f179f(l, lid0, t42, (t46.as_ptr() as *const u8), 0u32, (t52.as_ptr() as *const u8), 0u32, t53);
			x22 = bsl_r(t42, t54, x22);
			let t55 = splat(4294967295u32);
			let t56 = ceq_r(x22, t55);
			let mut t57 = [Z; 8];
			let t58 = and_r(t42, t56);
			let t59 = bic_r(t42, t56);
			{
				t57 = bsl_r(t58, t0, t57);
			}
			{
				t57 = bsl_r(t59, x22, t57);
			}
			let t60 = add64(x15, splat64((((384u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)));
			let t61: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add(((((384u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)) as u64 as usize));
			sta_u32(t60, t42, t57);
			let t62 = x20;
			x20 = (x20).wrapping_add(1u32);
		}
	}
	let t63 = icdd31180e52d8fa3(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = i98000ec6418ffc60(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t64 = live;
	loop {
		// Lanes part: each its own rounds.
		let t65 = iota(x26);
		let t66 = clt_r(t65, x25);
		t64 = and_r(t64, t66);
		if !(any(&t64)) { break; }
		let t67 = iota(0u32);
		let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t67[r], vdupq_n_u32(168)));
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t67[r], vdupq_n_u32(168)));
		let t70 = cat_w(lo(t68), lo(t69));
		let t71 = add64(splat64((((t63.as_ptr() as *const u8)) as usize as u64)), t70);
		let t72 = cat_w(lo(t71), hi(t71));
		let t73 = ifdf6f5c18983262b(l, lid0, t64, t72, t65);
		let mut t74 = [Z; 8];
		let t75 = and_r(t64, t73);
		let t76 = bic_r(t64, t73);
		{
			let t77 = splat(1u32);
			t74 = bsl_r(t75, t77, t74);
		}
		{
			t74 = bsl_r(t76, t0, t74);
		}
		let t78 = add_r(x24, t74);
		x24 = bsl_r(t64, t78, x24);
		let t79 = and_r(t64, live);
		x26 = x26.wrapping_add(x10);
	}
	let t80 = if51a790d983f2876(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t80);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t81 = splat(4u32);
		let t82 = mul_r(t81, x13);
		let t83 = splat(400u32);
		let t84 = add_r(t83, t82);
		let t85: [uint32x4_t; 8] = lo(t84);
		let t86 = add64(x15, cat_w(t85, [Z; 8]));
		staf_u32(t86, x24);
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t87 = ceq_r(t40, t0);
		let t88 = and_r(live, t87);
		{
			let t89 = splat(4u32);
			let t90 = mul_r(t89, x13);
			let t91 = splat(400u32);
			let t92 = add_r(t91, t90);
			let t93: [uint32x4_t; 8] = lo(t92);
			let t94 = add64(x15, cat_w(t93, [Z; 8]));
			sta_u32(t94, t88, x24);
		}
	}
}

/// `atoms_of`.
#[inline(never)]
pub(super) unsafe fn ia2e021fc18694ff3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [[u8; 16]; 32] {
	let [mut x1_0, mut x1_8] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	x1_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = add64(x0, splat64(40u64));
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 32];
	let t4 = words16(x1_0);
	let t5 = words16(x1_8);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8)); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(((t5[32 + j] as u64) << 32 | t5[j] as u64)); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
pub(super) unsafe fn ia309bdc976f74080(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !(0u64);
	} else {
		t0 = ((1u64).wrapping_shl((((x0) as u64)) as u32)).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `part_at`.
#[inline(never)]
pub(super) unsafe fn ia34314b151ecaf64(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [[Z; 8]; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x1);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = add_r(x1, t14);
	let t16 = mul_r(t5, t15);
	let t17 = add_r(t13, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(t11, cat_w(t18, [Z; 8]));
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t22, 64);
	let t24 = mul_r(t5, x2_0);
	let t25 = add_r(t23, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(t21, cat_w(t26, [Z; 8]));
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t30, 64);
	let t32 = mul_r(t5, x2_4);
	let t33 = add_r(t31, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(t29, cat_w(t34, [Z; 8]));
	let t36 = lda_u32(t35, live);
	x2_12 = sub_r(t36, x2_8);
	let t37 = sub_r(x2_4, x2_0);
	x2_16 = sub_r(t37, x2_12);
	x2_20 = sub_r(x2_0, x2_8);
	let mut t38 = [[0u8; 24]; 32];
	let t39 = words8(x2_0);
	let t40 = words8(x2_4);
	let t41 = words8(x2_8);
	let t42 = words8(x2_12);
	let t43 = words8(x2_16);
	let t44 = words8(x2_20);
	for j in 0..32 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..32 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `sort_items`.
#[inline(never)]
pub(super) unsafe fn ia36614d9a366b542(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i532572bbce96310f(l, lid0, live, x0b, x0i);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		(x2.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = [Z; 8];
		return res;
	}
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = add64(t5, splat64(8u64));
	let t7 = [Z; 8];
	sta_u32(t6, live, t7);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b as *const u8, t8, 64);
	let t10 = splat(12u32);
	ifb4a740fdafe1cce(l, lid0, live, t9, t10);
	let t11 = ix_on(live, t3);
	let t12 = ld_u64(x1b as *const u8, t11, 64);
	let t13 = splat(24u32);
	ifb4a740fdafe1cce(l, lid0, live, t12, t13);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = splat(32u32);
	ifb4a740fdafe1cce(l, lid0, live, t15, t16);
	let t17 = iota(x0i);
	let t18 = ix_on(live, t17);
	res = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t18, 40);
	return res;
}

/// `sk_vlen`.
#[inline(never)]
pub(super) unsafe fn ia41c074faecf0fb3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = ge64(x0, splat64(128u64));
		let t1 = and_r(t0, live);
		if !(any(&t1)) { break; }
		let t2 = x1;
		x1 = (x1).wrapping_add(1u32);
		x0 = shr64(x0, ((7u64) as u32));
	}
	res = x1;
	return res;
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn ia427031c97a79061(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i615185afd7811ae2(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 4160);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 4160);
		let t10 = splat(5u32);
		let t11 = i541d022b206bafb5(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 4160);
		let t15 = splat(3u32);
		let t16 = i541d022b206bafb5(l, lid0, live, t14, x3, t15);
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
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 4160);
			i54d201653c56da02(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 4160);
			let t24 = splat(1u32);
			let t25 = i541d022b206bafb5(l, lid0, t17, t23, x8, t24);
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
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 4160);
			let t37 = splat(1u32);
			let t38 = i541d022b206bafb5(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_start`.
#[inline(always)]
pub(super) unsafe fn ia4bc271e0c6c3979(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ie0b151389bea2a32(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, (*((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	return res;
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn ia5233aac5df961ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(((123i32) as u32));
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
						let mut t19: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(56))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(56))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t19) { break; }
						let t20 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t22, 56);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(((125i32) as u32));
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !(any(&t15)) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t35, 56);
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
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 56);
		let t47 = i41956e23d237f1ef(l, lid0, t42, t44, x2, t46, 4u32);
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
		let t52 = ld_u64(x0b as *const u8, t51, 56);
		x6 = i1f7d6104ba746771(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
			let t64 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t63, 56);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 56);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 56);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(((117i32) as u32));
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 56);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t89, 56);
				x7 = i41956e23d237f1ef(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 56);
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
							let t105 = splat64((((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8)) as usize as u64));
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i1f7d6104ba746771(l, lid0, t94, t96, t97, x7);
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
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32(((10u32) & 31) as i32)));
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

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn ia5c74719052128a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(((0i64) as u64));
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t9, 64);
		let t11 = iba06be11c7350d67(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `k0_args`.
#[inline(never)]
pub(super) unsafe fn ia723c6160b82215d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = splat64(((0i64) as u64));
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i5475825ebef91c59(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = and_r(t6, t8);
		if !(any(&t6)) { break; }
		let mut t9 = [Z; 8];
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64(((x0b) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		let t15 = i49649507f09e4211(l, lid0, t6, t14, x7);
		let t16 = mvn_r(t15);
		let t17 = and_r(t6, t16);
		if any(&t17) {
			t9 = orr_r(t9, t17);
		}
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r]));
		if any(&t18) {
			loop {
				let t19 = words8(t18);
				for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t20 = ix_on(t18, t0);
				let t21 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t20, 200);
				let t22 = iota(0u32);
				let t23 = words8(t22);
				stj_u64(t18, t21, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 48));
				let t24 = cat_w(lo(x2), [Z; 8]);
				let t25 = words8(t22);
				stj_u64(t18, t24, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 48));
				let t26 = words8(t22);
				stj_u64(t18, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 48));
				let t27 = splat64(((((-1i32) as i64)) as u64));
				let t28 = words8(t22);
				stj_u64(t18, t27, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t28[j] as usize * 48));
				let t29 = add64(x6, splat64(((1i64) as u64)));
				let t30 = x6;
				x6 = bsl_w(t18, t29, x6);
				let t31 = words8(t22);
				stj_u64(t18, t30, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t31[j] as usize * 48));
				let t32 = cat_w(lo(x7), [Z; 8]);
				let t33 = words8(t22);
				stj_u64(t18, t32, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t33[j] as usize * 48));
				let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t22[r], vdupq_n_u32(48)));
				let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t22[r], vdupq_n_u32(48)));
				let t36 = cat_w(lo(t34), lo(t35));
				let t37 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t36);
				let t38 = cat_w(lo(t37), hi(t37));
				ib4accc27c4548351(l, lid0, t18, x1b, x1i, 2u32, t38);
				if !(((0i32) != 0)) { break; }
			}
			let mut t39 = t18;
			loop {
				x9 = i447ca9777f6865c8(l, lid0, t39, x0b, x0i, x1b, x1i, x7, &mut (*x5));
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
		}
		let t43 = and_r(t6, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64(((x0b) as usize as u64)), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i3d52022d1a64dcbf(l, lid0, t43, t48, x4, x7);
		x7 = bsl_r(t43, t49, x7);
		t6 = and_r(t6, live);
	}
	if any(&live) {
		let t50 = splat(4294967295u32);
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn ia749d0e6f999daa2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = add64(arg1_w, splat64((3u64).wrapping_mul(4u64)));
			let t56: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((3u64).wrapping_mul(4u64)) as u64 as usize));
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
			let t68 = i9225d9aea2f3d601(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t69 = splat(8u32);
			let t70 = add_r(t68, t69);
			let t71 = clt_r(x9, t70);
			let t72 = and_r(live, t71);
			if any(&t72) {
				let t73 = i9225d9aea2f3d601(l, lid0, t72, (t40.as_ptr() as *const u8), 0u32);
				let t74 = i5b6da504ba9f24fe(l, lid0, t72, x12, t73);
				i64e426ca231596f2(l, lid0, t72, x12, (t67.as_ptr() as *const u8), 0u32, (t74.as_ptr() as *const u8), 0u32, x9);
			}
			let t75 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t76 = ix_on(live, t46);
			let t77 = ld_u32((t75.as_ptr() as *const u8) as *const u8, t76, 184);
			let t78 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t79 = mul_r(t77, t78);
			let t80 = clt_r(x9, t79);
			let t81 = and_r(live, t80);
			if any(&t81) {
				let t82 = i1f937ad230ade49f(l, lid0, t81, (t40.as_ptr() as *const u8), 0u32, x12);
				let t83 = ix_on(t81, t46);
				let t84 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t83, 64);
				let t85 = ix_on(t81, t46);
				let t86 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t85, 40);
				let t87 = ix_on(t81, t46);
				let t88 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t87, 40);
				let t89 = i2f55bcabb67d7702(l, lid0, t81, t84, t30, t86, t88);
				iad402907212d58b8(l, lid0, t81, x12, (t67.as_ptr() as *const u8), 0u32, (t82.as_ptr() as *const u8), 0u32, t89, x9);
			}
		}
	}
}

/// `k0_pass_place_inner`.
#[inline(never)]
pub(super) unsafe fn ia7d7c01e4ec33e08(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x18 = [[0u8; 136]; 32];
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x19: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x17] = [[Z; 8]; 7];
	let [mut x14, mut x15, mut x16] = [[Z; 16]; 3];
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
			x12 = t7;
			let t41 = (x10.as_mut_ptr() as *const u8);
			x13 = if7ed696b1c1b98ae(l, lid0, live, arg0, arg1_w, arg2_w, x9, t41, 0u32, &mut x11);
			let t42 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t43: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
			let t45 = splat64(((arg0) as usize as u64));
			x14 = if7427150a26a82ee(l, lid0, live, t45, t44);
			let t46 = addrs_w(x14, live);
			x15 = i1430872f3bdc90eb(l, lid0, live, arg0, arg2_w);
			let t47 = addrs_w(x15, live);
			let t48 = add64(arg1_w, splat64((13u64).wrapping_mul(4u64)));
			let t49: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((13u64).wrapping_mul(4u64)) as u64 as usize));
			let t50 = ldj_u32(|j| (t49[j] as *const u8) as *const u8);
			let t51 = splat64(((arg0) as usize as u64));
			x16 = if7427150a26a82ee(l, lid0, live, t51, t50);
			let t52 = addrs_w(x16, live);
			x17 = ifa3c062e7d5a68c9(l, lid0, live, x15);
			let t53 = words8(live);
			for j in 0..32 { if t53[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t54 = words8(live);
			for j in 0..32 { if t54[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t55 = iota(0u32);
			let t56 = words8(t55);
			stj_u32(live, t4, |j| ((x18.as_mut_ptr() as *const u8) as *mut u8).add(t56[j] as usize * 136));
			let t57 = words8(live);
			for j in 0..32 { if t57[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t58 = words8(t55);
			stj_u32(live, t4, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t58[j] as usize * 136));
			let t59 = words8(live);
			for j in 0..32 { if t59[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t60 = splat64(0u64);
			let t61 = words8(t55);
			stj_u64(live, t60, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t61[j] as usize * 136));
			let t62 = splat(if ((1i32) != 0) { 1 } else { 0 });
			let t63 = words8(t55);
			stj_u8(live, t62, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t63[j] as usize * 136));
			let t64 = add64(arg2_w, splat64(8u64));
			let t65: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((8u64) as u64 as usize));
			let t66 = ldj_u64(|j| (t65[j] as *const u8) as *const u8);
			let t67: [uint32x4_t; 8] = lo(t66);
			let t68 = words8(t55);
			stj_u32(live, t67, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t68[j] as usize * 136));
			x19 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x19) < (8u32))) { break; }
				let t69 = i3ca098e3b64bf091(l, lid0, live, x17);
				let t70 = splat(8u32);
				let t71 = mul_r(t70, x9);
				let t72 = splat(x19);
				let t73 = add_r(t71, t72);
				let t74 = splat(4u32);
				let t75 = mul_r(t74, t73);
				let t76 = add_r(t69, t75);
				let t77: [uint32x4_t; 8] = lo(t76);
				let t78 = add64(x14, cat_w(t77, [Z; 8]));
				let t79 = lda_u32(t78, live);
				let t80 = words8(t55);
				stj_u32(live, t79, |j| ((((x18.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x19) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t80[j] as usize * 136));
				let t81 = add64(arg1_w, splat64(((((4u32).wrapping_add(x19)) as u64)).wrapping_mul(4u64)));
				let t82: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add((((((4u32).wrapping_add(x19)) as u64)).wrapping_mul(4u64)) as u64 as usize));
				let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
				let t84 = splat64(((arg0) as usize as u64));
				let t85 = if7427150a26a82ee(l, lid0, live, t84, t83);
				let t86 = words8(t55);
				stj_u64(live, t85, |j| ((((x18.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x19) as u64)).wrapping_mul(8u64)) as usize) as *mut u8).add(t86[j] as usize * 136));
				let t87 = x19;
				x19 = (x19).wrapping_add(1u32);
			}
			let t88 = (x10.as_mut_ptr() as *const u8);
			let t89 = (x18.as_mut_ptr() as *const u8);
			let t90 = i7f23467379c44067(l, lid0, live, t88, 0u32, t89, 0u32, x13, &mut x12);
		}
	}
}

/// `atom_mix`.
#[inline(always)]
pub(super) unsafe fn ia858903c87028707(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = eor_r(x0, x1);
	x0 = mul64(t0, splat64(11400714819323198485u64));
	let t1 = shr64(x0, ((29u64) as u32));
	res = eor_r(x0, t1);
	return res;
}

/// `keys_of`.
#[inline(never)]
pub(super) unsafe fn ia870210322eed996(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	x3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(24u64));
		let t7 = lda_u32(t6, live);
		let t8 = splat(x4);
		let t9 = clt_r(t8, t7);
		let t10 = and_r(t9, live);
		if !(any(&t10)) { break; }
		let t11 = ix_on(live, t3);
		let t12 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t11, 40);
		let t13 = ix_on(live, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		x5 = id6c2bbc0cacd21a8(l, lid0, live, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t24 = splat(x7);
			let t25 = clt_r(t24, x5);
			let t26 = and_r(t25, x6);
			let t27 = and_r(t26, live);
			if !(any(&t27)) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t32);
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t37 = cat_w(t35, t36);
			let t38 = add64(t34, t37);
			let t39 = add64(t38, splat64((((x7) as u64)).wrapping_mul(4u64)));
			let t40 = lda_u32(t39, live);
			let t41 = splat(x7);
			x6 = ceq_r(t40, t41);
			let t42 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		x3 = orr_r(x3, x6);
		let t43 = ix_on(live, t1);
		let t44 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = t44;
		let t46 = splat(1u32);
		let t47 = add_r(t44, t46);
		let t48 = words8(t1);
		stj_u32(live, t47, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 184));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t51 = cat_w(lo(t49), lo(t50));
		let t52 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64)), t51);
		let t53 = cat_w(lo(t52), hi(t52));
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
		let t56 = cat_w(t54, t55);
		let t57 = add64(t53, t56);
		sta_u32(t57, live, x5);
		let t58 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t59 = splat(8u32);
	let t60 = cle_r(x2, t59);
	let t61 = mvn_r(x3);
	let t62 = and_r(t60, t61);
	let t63 = and_r(t62, live);
	if any(&t63) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t64 = splat(x8);
			let t65 = clt_r(t64, x2);
			let t66 = and_r(t65, live);
			if !(any(&t66)) { break; }
			let t67 = ix_on(live, t1);
			let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
			let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t71 = cat_w(lo(t69), lo(t70));
			let t72 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t71);
			let t73 = cat_w(lo(t72), hi(t72));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t68[r]));
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t68[r]));
			let t76 = cat_w(t74, t75);
			let t77 = add64(t73, t76);
			let t78 = add64(t77, splat64((((x8) as u64)).wrapping_mul(4u64)));
			let t79 = splat(x8);
			sta_u32(t78, live, t79);
			let t80 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t81 = ix_on(live, t1);
		let t82 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t81, 184);
		let t83 = t82;
		let t84 = splat(1u32);
		let t85 = add_r(t82, t84);
		let t86 = words8(t1);
		stj_u32(live, t85, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 184));
		let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64)), t89);
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t83[r]));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t83[r]));
		let t94 = cat_w(t92, t93);
		let t95 = add64(t91, t94);
		sta_u32(t95, live, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn ia87eab4cadf06ce8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(((0i64) as u64));
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t9, 64);
		let t11 = ifd15e5b3859e8699(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `consolidate_digests_items_n`.
#[inline(never)]
pub(super) unsafe fn ia91f89d7c3e906c5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	let t12 = i1a6450ccb336631b(l, lid0, live, (t8.as_ptr() as *const u8), 0u32);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		let t16 = [Z; 8];
		t13 = bsl_r(t14, t16, t13);
	}
	if any(&t15) {
		let t17 = i8f5c2dc3a8947b95(l, lid0, t15, (t8.as_ptr() as *const u8), 0u32);
		let t18 = splat(64u32);
		let t19 = add_r(t17, t18);
		let t20 = splat(1u32);
		let t21 = sub_r(t19, t20);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t21[r], vdupq_n_s32(-6)));
		t13 = bsl_r(t15, t22, t13);
	}
	res = t13;
	return res;
}

/// `merge_ranks_items_inner`.
#[inline(never)]
pub(super) unsafe fn ia986948c62654387(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = ie51e5d2a246e75f2(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = ie51e5d2a246e75f2(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = ie51e5d2a246e75f2(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = ie51e5d2a246e75f2(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `stat_items`.
#[inline(never)]
pub(super) unsafe fn iaa1c5ac16ab33bdf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12u64 as usize).wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24u64 as usize).wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12u64 as usize).wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24u64 as usize).wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12u64 as usize).wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24u64 as usize).wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (((a0).wrapping_mul(a1)).wrapping_add((a2).wrapping_mul(a3))).wrapping_add((a4).wrapping_mul(a5));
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

/// `sk_page_at`.
#[inline(never)]
pub(super) unsafe fn iaaaebcf6db95ecd5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(24u64));
	let t1 = lda_u64(t0, live);
	x2 = sub64(x1, t1);
	let t2 = add64(x0, splat64(24u64));
	let t3 = lda_u64(t2, live);
	let t4 = ge64s(x1, t3);
	let t5 = ge64s(x2, splat64(((0i64) as u64)));
	let t6 = and_r(t4, t5);
	let t7 = lt64s(x2, splat64(((4096i64) as u64)));
	let t8 = and_r(t6, t7);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, t8);
	let t11 = bic_r(live, t8);
	{
		let t12: [uint32x4_t; 8] = lo(x2);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(4294967295u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline(always)]
pub(super) unsafe fn iabf8a19d797feadd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

