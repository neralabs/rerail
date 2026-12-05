//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_rowsout_items_n`.
pub(super) unsafe fn i41020981979d7b81(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t13 = i86be5c68b4e5ff9a(l, lid0, live, t12);
		t4 = i77d0fa05e70b412e(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `house_adds`.
pub(super) unsafe fn i411829d62076c300(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x12 = [[0u8; 200]; 8];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3 = cgt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = t0 & x7;
			let mut t5: R<2> = x7;
			if any(&t4) {
				let t6: R<4>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[8 + j] = (t11 >> 32) as u32;
					}
					t6 = regs4(t8);
				} else {
					let t12 = i0c88de8a5efaa496(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<4>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 16];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[8 + j] = (t18 >> 32) as u32;
					}
					t13 = regs4(t15);
				} else {
					t13 = ia800141171dd07c5(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = bsl_r(t4, t19, t5);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21 = t0 & x7;
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		let t23 = t0 & live;
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = t25 & t26;
			if !any(&t25) { break; }
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = regs2(t29);
			} else {
				let t32 = i529b6981f76f2f69(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t27[r]), vreinterpretq_s32_u32(t33[r]))));
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34 = t25 & x10;
				let mut t35: R<2> = x10;
				if any(&t34) {
					let t36: R<4>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = regs4(t38);
					} else {
						let t42 = i6f40dc79b0e1cf37(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<4>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 16];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[8 + j] = (t48 >> 32) as u32;
						}
						t43 = regs4(t45);
					} else {
						t43 = ia800141171dd07c5(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = bsl_r(t34, t49, t35);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51 = t25 & x10;
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t51, t52, res);
				live = live & !t51;
			}
			let t53 = t25 & live;
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = t25 & live;
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t55, res);
				live = live & !live;
			}
			if any(&live) {
				let t56: R<4>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = regs4(t58);
				} else {
					t56 = ia800141171dd07c5(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = splat64(arg0 as usize as u64);
				let t63 = splat(x4);
				let t64 = i851e628b688fdd07(l, lid0, live, t62, t63, 0u32, t56);
				let t65 = words2(live);
				for j in 0..8 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
				x13 = i2a4fc91557d96312(l, lid0, live, x12.as_mut_ptr() as *const u8, 0u32);
				let mut t66 = live;
				loop {
					let t67 = splat(4294967295u32);
					let t68 = cne_r(x13, t67);
					t66 = t66 & t68;
					if !any(&t66) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t69 = t66 & x14;
						let mut t70: R<2> = x14;
						if any(&t69) {
							let t71 = splat64(arg0 as usize as u64);
							let t72 = splat(x4);
							let t73 = splat(x15);
							let t74 = i78e6e122052598cd(l, lid0, t69, t71, t72, x13, t73);
							let t75: R<4>;
							let t76 = bits(&t69);
							if t76.count_ones() <= 2 {
								let mut t77 = [0u32; 16];
								let mut t78 = t76;
								while t78 != 0 {
									let j = t78.trailing_zeros() as usize;
									t78 &= t78 - 1;
									let t79 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t80: u64 = t79 as u64;
									t77[j] = t80 as u32;
									t77[8 + j] = (t80 >> 32) as u32;
								}
								t75 = regs4(t77);
							} else {
								t75 = ia800141171dd07c5(l, lid0, t69, x1, x5, x15);
							}
							let t81 = eq64(t74, t75);
							t70 = bsl_r(t69, t81, t70);
						}
						x14 = t70;
						let t82 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t83 = t66 & x14;
					{
						let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t83, t84, res);
						live = live & !t83;
					}
					let t85 = t66 & live;
					x13 = i2a4fc91557d96312(l, lid0, t85, x12.as_mut_ptr() as *const u8, 0u32);
					t66 = t66 & live;
				}
				if any(&live) {
					let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t86, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `tr_pop`.
pub(super) unsafe fn i412ecdb9784371a8(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < 32u32) { break; }
		x1 = x1.wrapping_add(x0.wrapping_shr(x2 as u32) & 1u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `wv_proposer`.
pub(super) unsafe fn i413db7b18b690995(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x9] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i66edb5c57cb2f23f(l, lid0, live, x0b, x0i, x1);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	let t1 = Z2;
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = t4 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = splat(33423360u32);
	let t11 = t9 & t10;
	x4 = R(core::array::from_fn(|r| vshlq_u32(t11[r], vnegq_s32(vdupq_n_s32((17u32 & 31) as i32)))));
	let t12 = splat(4294967295u32);
	x5 = t12;
	x6 = x1;
	let t13 = ix_on(live, t2);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = i57573a10148c7564(l, lid0, live, t14, x1);
	let t16 = splat(2u32);
	let t17 = cne_r(t15, t16);
	let t18 = ceq_r(x4, t1);
	let t19 = t17 | t18;
	let t20 = live & !t19;
	let mut t21: R<2> = t19;
	if any(&t20) {
		let t22: R<2>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = words2(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i5509b4d9d2ba88f5(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t22 = regs2(t25);
		} else {
			t22 = i62c685f701bf73f1(l, lid0, t20, x0b, x0i, x1);
		}
		t21 = bsl_r(t20, t22, t21);
	}
	let t28 = live & t21;
	{
		res = bsl_r(t28, t12, res);
		live = live & !t28;
	}
	if any(&live) {
		let t29 = ix_on(live, t2);
		let t30 = ld_u64(x0b as *const u8, t29, 120);
		let t31 = ix_on(live, t2);
		let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 120);
		let t33 = ix_on(live, t2);
		let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
		let t35 = ix_on(live, t2);
		let t36 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t35, 120);
		let t37 = ix_on(live, t2);
		let t38 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t37, 120);
		let t39 = ix_on(live, t2);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t40);
			let t44 = words2(x1);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
				t45[j] = t47;
			}
			t41 = regs2(t45);
		} else {
			t41 = ic0feac778f5355a9(l, lid0, live, t40, x1);
		}
		let t48 = i926b6ac31b2c1475(l, lid0, live, t30, t32, t34, t36, t38, x0b.wrapping_add(40u64 as usize), x0i, t41, t12, t1, t1, t1, t12);
		x8 = 0u32;
		let mut t49 = live;
		loop {
			let t50: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))));
			let t51 = cne_r(t50, t1);
			let t52: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x8 < 8u32 { u32::MAX } else { 0 }), t51[r])));
			t49 = t49 & t52;
			if !any(&t49) { break; }
			let mut t53 = Z2;
			let t54 = ix_on(t49, t2);
			let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 120);
			let t56: R<2>;
			let t57 = bits(&t49);
			if t57.count_ones() <= 2 {
				let t58 = words4(t55);
				let t59 = words2(x6);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
					t60[j] = t62;
				}
				t56 = regs2(t60);
			} else {
				t56 = icbe997ebadc373c4(l, lid0, t49, t55, x6);
			}
			let t63 = splat(4u32);
			let t64 = t63 * t56;
			let t65 = splat(8u32);
			let t66 = t65 + t64;
			let t67 = t63 * t66;
			let t68 = x6 + t67;
			x6 = bsl_r(t49, t68, x6);
			let t69: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))));
			let t70 = splat(1u32);
			let t71 = t69 & t70;
			let t72 = ceq_r(t71, t1);
			let t73 = t49 & !t72;
			let mut t74: R<2> = t72;
			if any(&t73) {
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words2(x6);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i5509b4d9d2ba88f5(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t77[j]);
						t78[j] = vgetq_lane_u32::<0>(t80[0]);
					}
					t75 = regs2(t78);
				} else {
					t75 = i62c685f701bf73f1(l, lid0, t73, x0b, x0i, x6);
				}
				t74 = bsl_r(t73, t75, t74);
			}
			let t81 = t49 & t74;
			if any(&t81) {
				t53 = t53 | t81;
			}
			let t82: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t49[r], live[r]), t53[r])));
			if any(&t82) {
				let t83 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] + t70;
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t82, t83, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				x9 = i66edb5c57cb2f23f(l, lid0, t82, t48.as_ptr() as *const u8, 0u32, x6);
				let t84 = clt_r(x9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t85 = t82 & t84;
				{
					(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t85, x9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
					x5 = bsl_r(t85, x6, x5);
				}
			}
			let t86 = t49 & live;
			let t87 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		res = bsl_r(live, x5, res);
		live = live & !live;
	}
	res
}

/// `ch_insert_patterns`.
pub(super) unsafe fn i418255411e7e46a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(484usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(480usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(488usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	't0: loop {
		if !(x6 < x1) { break; }
		't1: {
			x7 = 2656u32.wrapping_add(16u32.wrapping_mul(x6));
			x8 = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned();
			x9 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			if (((x0.wrapping_add((((x7).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
				break 't1;
			}
			x10 = idc59bd580cf65de2(l, lid0, live, x0, x1, x4, x6);
			x11 = 0u32;
			't2: loop {
				if !(x11 < x9) { break; }
				't3: {
					x12 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x8.wrapping_add(x11))) as u64) as usize) as *const u32).read_unaligned();
					x13 = (x0.wrapping_add((x12.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
					x14 = x12.wrapping_add(48u32);
					let mut t4: bool = x10;
					if t4 {
						let t5 = i991df96d0f74333b(l, lid0, live, x0, x12);
						t4 = t5 == 3u32;
					}
					if t4 {
						break 't3;
					}
					i9d3cf762b0b59a8f(l, lid0, live, x0, x12);
					x15 = 0u32;
					't6: loop {
						if !(x15 < x13) { break; }
						x16 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
						x17 = (x0.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x18 = (x0.wrapping_add((x14.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x19 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x20 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						let mut t7: bool = x16 == 2u32;
						if t7 {
							t7 = (x19 & 33423360u32) != 0u32;
						}
						if t7 {
							x21 = (x0.wrapping_add((x14.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
							x22 = ib9586f6cc7133904(l, lid0, live, x0, x14);
							x23 = 0u32;
							't8: loop {
								if !(x23 < 8u32) { break; }
								if (((((x19).wrapping_shr(((17u32).wrapping_add(x23)) as u32)) & (1u32))) != (0u32)) {
									let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x22, x21, 1u32);
									x24 = (x0.wrapping_add((x22.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
									let mut t10: bool = x24 != 0u32;
									if t10 {
										let t11: u32 = (x0.wrapping_add((x22.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | x24.wrapping_shl(16u32 as u32);
										t10 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, (x0.wrapping_add((x22.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned(), t11);
									}
									if t10 {
										let t12 = x5;
										x5 = x5.wrapping_add(1u32);
									}
								}
								if (((x19).wrapping_shr((((17u32).wrapping_add(x23)).wrapping_add(1u32)) as u32)) == (0u32)) {
									break 't8;
								}
								x22 = ib9586f6cc7133904(l, lid0, live, x0, x22);
								let t13 = x23;
								x23 = x23.wrapping_add(1u32);
							}
						}
						let mut t14: bool = x16 != 5u32;
						if t14 {
							t14 = x16 != 7u32;
						}
						let mut t15: bool = t14;
						if t15 {
							t15 = x16 != 9u32;
						}
						let mut t16: bool = t15;
						if t16 {
							t16 = (x19 & 255u32) == 255u32;
						}
						let mut t17: bool = t16;
						if t17 {
							t17 = x20 != 0u32;
						}
						let mut t18: bool = t17;
						if t18 {
							t18 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x17, x18 | x20.wrapping_shl(16u32 as u32));
						}
						if t18 {
							let t19 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x25 = 0u32;
						x26 = 0u32;
						loop {
							if !(x26 < x18) { break; }
							x27 = (x0.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x26)))) as u64) as usize) as *const u32).read_unaligned();
							let mut t20: bool = x27 == 1u32;
							if !t20 {
								t20 = x27 == 4u32;
							}
							let mut t21: bool = t20;
							if !t21 {
								t21 = x27 == 5u32;
							}
							if t21 {
								x25 = x25 | 1u32.wrapping_shl(x26 as u32);
							}
							let t22 = x26;
							x26 = x26.wrapping_add(1u32);
						}
						let mut t23: bool = x16 == 1u32;
						if t23 {
							t23 = (x19.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
						}
						let mut t24: bool = t23;
						if t24 {
							t24 = (x19 & 255u32) == 255u32;
						}
						let mut t25: bool = t24;
						if t25 {
							t25 = x25 != 0u32;
						}
						let mut t26: bool = t25;
						if t26 {
							t26 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x17, x18 | x25.wrapping_shl(16u32 as u32));
						}
						if t26 {
							let t27 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x14 = x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x18))));
						let t28 = x15;
						x15 = x15.wrapping_add(1u32);
					}
				}
				let t29 = x11;
				x11 = x11.wrapping_add(1u32);
			}
		}
		let t30 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `cache_commit_commit_items_inner`.
pub(super) unsafe fn i418c164e68e65273(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i66b001245f125e5d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i66b001245f125e5d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_hex`.
pub(super) unsafe fn i41b52dc14952741b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3: R<2> = lo(x1);
		let t4 = x0 + cat_w(t3, Z2);
		let t5 = lda_u8(t4, t1);
		let t6 = splat(43i32 as u32);
		let t7 = ceq_r(t5, t6);
		t2 = bsl_r(t1, t7, t2);
	}
	let t8 = t2 & live;
	if any(&t8) {
		let t9 = splat(1u32);
		let t10 = x1 + t9;
		let t11 = x1;
		x1 = t10;
	}
	let t12 = ceq_r(x1, x2);
	let t13 = t12 & live;
	if any(&t13) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t14 = live;
	loop {
		let t15 = clt_r(x1, x2);
		t14 = t14 & t15;
		if !any(&t14) { break; }
		let t16: R<2> = lo(x1);
		let t17 = x0 + cat_w(t16, Z2);
		x4 = lda_u8(t17, t14);
		let t18 = splat(48u32);
		let t19 = x4 - t18;
		let t20 = splat(10u32);
		let t21 = clt_r(t19, t20);
		let mut t22 = Z2;
		let t23 = t14 & t21;
		let t24 = t14 & !t21;
		{
			let t25 = x4 - t18;
			t22 = bsl_r(t23, t25, t22);
		}
		{
			let t26 = splat(32u32);
			let t27 = x4 | t26;
			let t28 = splat(97u32);
			let t29 = t27 - t28;
			let t30 = splat(6u32);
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
				let t38 = splat(16u32);
				t32 = bsl_r(t34, t38, t32);
			}
			t22 = bsl_r(t24, t32, t22);
		}
		x5 = t22;
		let t39 = splat(16u32);
		let t40 = ceq_r(x5, t39);
		let t41 = t40 & t14;
		if any(&t41) {
			let t42 = splat(4294967295u32);
			res = bsl_r(t14, t42, res);
			live = live & !t14;
		}
		let t43 = t14 & live;
		if any(&t43) {
			let t44 = x3 * splat64(16u64);
			let t45: R<2> = lo(x5);
			let t46 = t44 + cat_w(t45, Z2);
			x3 = bsl_w(t14, t46, x3);
			let t47 = lt64(splat64(4294967295u64), x3);
			let t48 = t47 & t14;
			if any(&t48) {
				let t49 = splat(4294967295u32);
				res = bsl_r(t14, t49, res);
				live = live & !t14;
			}
		}
		let t50 = t14 & live;
		let t51 = splat(1u32);
		let t52 = x1 + t51;
		let t53 = x1;
		x1 = t52;
		t14 = t14 & live;
	}
	if any(&live) {
		let t54: R<2> = lo(x3);
		res = bsl_r(live, t54, res);
		return res;
	}
	res
}

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i41f7a573c6422e95(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn i41fc45fed15a0d11(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t13 = i86be5c68b4e5ff9a(l, lid0, live, t12);
		t4 = i77d0fa05e70b412e(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `wv_group_work`.
pub(super) unsafe fn i42119ba7ec5c2466(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: *const u8, x5: u32, x6: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x6);
	let t2 = splat(2u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x4 as usize as u64);
			let t12 = iota(x5);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, t4, t11, t12, t13);
		}
		let t14 = ix_on(t4, t6);
		let t15 = ld_u32(x4 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i5ea6efd146c1e7fe(l, lid0, t4, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		t5 = bsl_r(t4, t23, t5);
	}
	let t24 = live & t5;
	{
		let t25 = Z2;
		res = bsl_r(t24, t25, res);
		live = live & !t24;
	}
	if any(&live) {
		let t26 = Z2;
		x7 = t26;
		x8 = t26;
		let t27 = iota(x5);
		let t28 = ic62722e6e7455203(l, lid0, live, arg0, x1, x2, x4, t27, x3);
		let t29 = t28.as_ptr() as *const u8;
		x9 = i413db7b18b690995(l, lid0, live, t29, 0u32, x6, &mut x7, &mut x8);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x9, t30);
		let mut t32 = Z2;
		let t33 = live & t31;
		let t34 = live & !t31;
		{
			t32 = bsl_r(t33, x7, t32);
		}
		{
			t32 = bsl_r(t34, t26, t32);
		}
		let t35 = x8 + t32;
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `one_chunk`.
pub(super) unsafe fn i423a09ceaa830246(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `phase_sketch`.
pub(super) unsafe fn i42512b2b1f2f16a7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z2;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = if760e5411abc21d8(l, lid0, splat(u32::MAX), a1, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		i8658ba6f8ff7fb00(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x15 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x1);
	x16 = ieae8c45a690e4b58(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z2;
		let t6 = ceq_r(t4, t5);
		let t7 = live & t6;
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<2>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = iab593072f32645aa(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = regs2(t13);
				t10 = !t11;
			}
			let t16 = t10 & t7;
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t19 = i120d37b0b793a85f(l, lid0, splat(u32::MAX), x0, x1);
	ibfe7217759d6705a(l, lid0, x9, t19.as_ptr(), x3, x4, x5, arg8);
	i17ae68ac2774b894(l, lid0, x9, a1, a0, x1, x16, x3, x4, x5, arg8);
	x17 = i1be39dc59a780c38(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t20 = iota(x4);
		let t21 = Z2;
		let t22 = ceq_r(t20, t21);
		let t23 = live & t22;
		{
			let t24 = splat(8u32);
			let t25 = i9768c76b245be2e4(l, lid0, t23, arg5, 1u32, x17, t24);
			let t26 = bits(&t23);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t25)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x18 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t27 = i1be39dc59a780c38(l, lid0, x9, x1, x18, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29 = Z2;
		let t30 = ceq_r(t28, t29);
		let t31 = live & t30;
		{
			let t32: R<2>;
			let t33 = bits(&t31);
			let mut t34 = [0u32; 8];
			let mut t35 = t33;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t34[j] = t36;
			}
			t32 = regs2(t34);
			let t37 = splat(8u32.wrapping_mul(x3));
			let t38 = t32 + t37;
			let t39 = bits(&t31);
			let t40 = words2(t38);
			let t41 = words2(x17);
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t40[j], x18, t41[j], 1u32);
			}
		}
	}
}

/// `chains_scan_items_inner`.
pub(super) unsafe fn i42598bd0625d71f7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4842ca45fcc05a3d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4842ca45fcc05a3d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn i4274c44b9f1f600d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ia9b765aa992d1b55(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ief1e61236c7f4f8c(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ief1e61236c7f4f8c(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `own_live`.
pub(super) unsafe fn i42a08971bbee92ff(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i456c95713523fd2f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i40192711ddedcab6(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ic82fd22c545d7b01(l, lid0, t4, x0, x6);
			let t7 = i306aa01d6508df8e(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `ft_at`.
#[inline]
pub(super) unsafe fn i42df9b8a8d868343(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if736152a29a6eb13(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i42f397fb796f1a13(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib63be0e191b3096d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib63be0e191b3096d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `plan_order_patterns_items_n`.
#[inline]
pub(super) unsafe fn i42f8329500eb5c0d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_sort_items_n`.
pub(super) unsafe fn i433cfc3027aea9ec(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = ib0eeb4d2eb0ebbbe(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i328d74c65302bc47(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(16usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i4367f4c19bc20b8b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 312]; 8] {
	let mut x2 = [[0u8; 312]; 8];
	let mut live = k;
	let mut res: [[u8; 312]; 8] = [[0u8; 312]; 8];
	if !any(&live) { return res; }
	let t0 = if71359aadf1d9fd1(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 216); } }
	let t2 = ib9507f17ac7b4be4(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words2(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *mut u8).add(t5[j] as usize * 312));
	let t6 = ia03c8e1ff5d46667(l, lid0, live, x0b, x0i, x1);
	let t7 = words2(live);
	for j in 0..8 { if t7[j] != 0 { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 80); } }
	let t8 = ia2646bef3643259a(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize), 0u32);
	let t9 = words2(t4);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *mut u8).add(t9[j] as usize * 312));
	let t10 = ix_on(live, t4);
	let t11 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *const u8, t10, 312);
	let t12 = splat(8u32);
	let t13 = t11 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x1 as *const u8, t14, 1);
	let t16 = words2(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(224u64 as usize) as *mut u8).add(t16[j] as usize * 312));
	let t17 = splat(1u32);
	let t18 = words2(t4);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t18[j] as usize * 312));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t4);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t20, 312);
		let t22 = ix_on(t19, t4);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *const u8, t22, 312);
		let t24 = clt_r(t21, t23);
		t19 = t19 & t24;
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t4);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t25, 312);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words2(t4);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t29[j] as usize * 312));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *const [u8; 312]).read_unaligned(); } }
	return res;
}

/// `wave_head_claim_items_n`.
#[inline]
pub(super) unsafe fn i437ec60fb4d00375(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `shape_ix_col`.
#[inline]
pub(super) unsafe fn i439450e6d7138323(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)).wrapping_add(8u32).wrapping_add(x2) as u64) as usize) as *const u8).read_unaligned() as u32;
	return res;
}

/// `sk_sat_add`.
pub(super) unsafe fn i439aef31cc1a78b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 + x1;
	let t1 = lt64(t0, x0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(18446744073709551615u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 + x1;
		t2 = bsl_w(t4, t6, t2);
	}
	res = t2;
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn i43d0fbee369d1fce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z2;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words4(x1);
				let mut x1_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = words2(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x1);
				t7[j] = x1_j as u32;
				t7[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs4(t7);
				let mut t8 = words2(x2);
				t8[j] = x2_j as u32;
				x2 = regs2(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = t1 & t10;
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = x2 - t1;
	}
	let t12 = splat(1u32);
	res = x2 + t12;
	return res;
}

/// `po_added`.
pub(super) unsafe fn i43ec83f4a3e2ab28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = ie97479e23b5acb05(l, lid0, live, a0, 65536u64);
	let t1 = i3945503ec1602e5e(l, lid0, live, t0, a1);
	let t2 = ie070f1a2064cd147(l, lid0, live, x2, t1);
	let t3 = i3945503ec1602e5e(l, lid0, live, x1, t2);
	let t4 = ie97479e23b5acb05(l, lid0, live, a2, 65536u64);
	res = i3945503ec1602e5e(l, lid0, live, t3, t4);
	return res;
}

/// `probe_open`.
pub(super) unsafe fn i43eee77e4274d0b8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = ic82fd22c545d7b01(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22 = ceq_r(t19, t21);
	let t23 = live & !t22;
	let mut t24: R<2> = t22;
	if any(&t23) {
		let t25 = ix_on(t23, t0);
		let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
		let t27 = Z2;
		let t28 = ceq_r(t26, t27);
		let t29 = t23 & t28;
		let mut t30: R<2> = t28;
		if any(&t29) {
			let t31 = ix_on(t29, t0);
			let t32 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t31, 200);
			let t33 = splat(4294967295u32);
			let t34 = ceq_r(t32, t33);
			t30 = bsl_r(t29, t34, t30);
		}
		t24 = bsl_r(t23, t30, t24);
	}
	let t35 = live & t24;
	{
		live = live & !t35;
	}
	if any(&live) {
		let t36 = ix_on(live, t6);
		let t37 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t36, 80);
		let t38 = tst_r(t37, t37);
		let t39 = live & t38;
		if any(&t39) {
			let t40 = ix_on(t39, t0);
			let t41 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t40, 200);
			let t42 = Z2;
			let t43 = ceq_r(t41, t42);
			let t44 = t39 & t43;
			{
				live = live & !t44;
			}
			let t45 = t39 & live;
			if any(&t45) {
				let t46: R<2>;
				let t47 = bits(&t45);
				if t47.count_ones() <= 2 {
					let mut t48 = [0u32; 8];
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t48[j] = t50;
					}
					t46 = regs2(t48);
				} else {
					let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
					let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64(x0b as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					t46 = icf0024cbfeca44f8(l, lid0, t45, t55, t42);
				}
				let t56 = splat(16u32);
				let t57 = clt_r(t46, t56);
				let mut t58 = Z4;
				let t59 = t45 & t57;
				let t60 = t45 & !t57;
				if any(&t59) {
					let t61 = ix_on(t59, t6);
					let t62 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t61, 80);
					let t63: R<2>;
					let t64 = bits(&t59);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 8];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t65[j] = t67;
						}
						t63 = regs2(t65);
					} else {
						let t68: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t69: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = splat64(x0b as usize as u64) + t70;
						let t72 = cat_w(lo(t71), hi(t71));
						t63 = icf0024cbfeca44f8(l, lid0, t59, t72, t42);
					}
					let t73 = splat(8u32);
					let t74 = t73 * t63;
					let t75 = splat(648u32);
					let t76 = t75 + t74;
					let t77: R<2> = lo(t76);
					let t78 = t62 + cat_w(t77, Z2);
					let t79 = lda_u64(t78, t59);
					t58 = bsl_w(t59, t79, t58);
				}
				{
					let t80 = splat64(0u64);
					t58 = bsl_w(t60, t80, t58);
				}
				x3 = t58;
				let t81 = eq64(x3, splat64(0u64));
				let t82 = t45 & t81;
				{
					live = live & !t82;
				}
				let t83 = t45 & live;
				if any(&t83) {
					let t84 = ix_on(t83, t6);
					let t85 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t84, 80);
					let t86 = t85 + splat64(632u64);
					x4 = lda_u32(t86, t83);
					let t87 = splat(3u32);
					let t88 = words2(t0);
					stj_u32(t83, t87, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t88[j] as usize * 200));
					let t89: R<4>;
					let t90 = bits(&t83);
					if t90.count_ones() <= 2 {
						let t91 = words4(x3);
						let t92 = words2(x4);
						let mut t93 = [0u32; 16];
						let mut t94 = t90;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t91[8 + j] as u64) << 32 | t91[j] as u64, t92[j]);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t89 = regs4(t93);
					} else {
						t89 = ib9319917d47ffa77(l, lid0, t83, x3, x4);
					}
					let t97 = words2(t0);
					stj_u64(t83, t89, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t97[j] as usize * 200));
					let t98 = ix_on(t83, t6);
					let t99 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t98, 80);
					let t100: R<4>;
					let t101 = bits(&t83);
					if t101.count_ones() <= 2 {
						let mut t102 = [0u32; 16];
						let mut t103 = t101;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t105: u64 = t104 as u64;
							t102[j] = t105 as u32;
							t102[8 + j] = (t105 >> 32) as u32;
						}
						t100 = regs4(t102);
					} else {
						let t106: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t107: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64(x0b as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t100 = i67f0783701390ef3(l, lid0, t83, t110, 0u32);
					}
					let t111: R<2>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = words4(t100);
						let t114 = words2(x4);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as i64, t114[j]);
							t115[j] = t117;
						}
						t111 = regs2(t115);
					} else {
						t111 = i6d69a71eb8b38c81(l, lid0, t83, t100, x4);
					}
					let t118 = splat(4u32);
					let t119 = t118 * t111;
					let t120: R<2> = lo(t119);
					let t121 = x3 + cat_w(t120, Z2);
					let t122 = t99 + t121;
					let t123 = lda_u32(t122, t83);
					let t124 = words2(t0);
					stj_u32(t83, t123, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t124[j] as usize * 200));
					let t125 = words2(t0);
					stj_u32(t83, t42, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t125[j] as usize * 200));
					live = live & !t83;
				}
			}
		}
		if any(&live) {
			let t126 = ix_on(live, t0);
			let t127 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t126, 200);
			let t128 = Z2;
			let t129 = cne_r(t127, t128);
			let t130 = live & t129;
			let mut t131: R<2> = t129;
			if any(&t130) {
				let t132: R<2>;
				let t133 = bits(&t130);
				if t133.count_ones() <= 2 {
					let t134 = words2(x1);
					let mut t135 = [0u32; 8];
					let mut t136 = t133;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t134[j]);
						t135[j] = if t137 { u32::MAX } else { 0 };
					}
					t132 = regs2(t135);
				} else {
					t132 = ia78294e5de7c4f9e(l, lid0, t130, x0b, x0i, x1);
				}
				let t138 = !t132;
				t131 = bsl_r(t130, t138, t131);
			}
			let t139 = live & t131;
			if any(&t139) {
				let t140 = ix_on(t139, t0);
				let t141 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t140, 200);
				let t142 = words2(t0);
				stj_u32(t139, t141, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t142[j] as usize * 200));
				live = live & !t139;
			}
			if any(&live) {
				let t143 = i9b5bde469a155604(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t144 = live & t143;
				{
					live = live & !t144;
				}
				if any(&live) {
					let t145 = ix_on(live, t0);
					let t146 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t145, 200);
					let t147 = ceq_r(t146, t128);
					let t148 = live & t147;
					{
						live = live & !t148;
					}
					if any(&live) {
						x5 = t128;
						let mut t149 = live;
						loop {
							let t150 = ix_on(t149, t0);
							let t151 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t150, 200);
							let t152 = clt_r(x5, t151);
							let t153 = t149 & t152;
							let mut t154: R<2> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t155, 80);
								let t157 = clt_r(x5, t156);
								t154 = bsl_r(t153, t157, t154);
							}
							let t158 = t149 & t154;
							let mut t159: R<2> = t154;
							if any(&t158) {
								let t160 = ix_on(t158, t6);
								let t161 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t160, 80);
								let t162: R<2> = lo(x5);
								let t163 = t161 + cat_w(t162, Z2);
								let t164 = lda_u8(t163, t158);
								let t165: R<2>;
								let t166 = bits(&t158);
								if t166.count_ones() <= 2 {
									let t167 = words2(x5);
									let mut t168 = [0u32; 8];
									let mut t169 = t166;
									while t169 != 0 {
										let j = t169.trailing_zeros() as usize;
										t169 &= t169 - 1;
										let t170 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t167[j]);
										t168[j] = t170;
									}
									t165 = regs2(t168);
								} else {
									let t171: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
									let t172: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
									let t173 = cat_w(lo(t171), lo(t172));
									let t174 = splat64(x0b as usize as u64) + t173;
									let t175 = cat_w(lo(t174), hi(t174));
									t165 = icf0024cbfeca44f8(l, lid0, t158, t175, x5);
								}
								let t176 = ceq_r(t164, t165);
								t159 = bsl_r(t158, t176, t159);
							}
							t149 = t149 & t159;
							if !any(&t149) { break; }
							let t177 = x5;
							x5 = x5 - t149;
						}
						x6 = 0u32;
						let mut t178 = live;
						loop {
							let mut t179 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t180 = ix_on(t178, t0);
								let t181 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t180, 200);
								t179 = clt_r(x5, t181);
							}
							t178 = t178 & t179;
							if !any(&t178) { break; }
							let mut t182 = Z2;
							let mut t183 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t184 = ix_on(t178, t0);
								let t185 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t184, 200);
								let t186 = splat(1u32);
								t183 = ceq_r(t185, t186);
							}
							let t187 = t178 & t183;
							let mut t188: R<2> = t183;
							if any(&t187) {
								let t189 = ix_on(t187, t6);
								let t190 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t189, 80);
								let t191 = ne64(t190, splat64(0u64));
								t188 = bsl_r(t187, t191, t188);
							}
							let t192 = t178 & t188;
							let mut t193: R<2> = t188;
							if any(&t192) {
								let t194 = ix_on(t192, t6);
								let t195 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 80);
								let t196 = cne_r(t195, t16);
								t193 = bsl_r(t192, t196, t193);
							}
							let t197 = t178 & t193;
							if any(&t197) {
								let t198 = ix_on(t197, t6);
								let t199 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t198, 80);
								let t200: R<2>;
								let t201 = bits(&t197);
								if t201.count_ones() <= 2 {
									let mut t202 = [0u32; 8];
									let mut t203 = t201;
									while t203 != 0 {
										let j = t203.trailing_zeros() as usize;
										t203 &= t203 - 1;
										let t204 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t202[j] = t204;
									}
									t200 = regs2(t202);
								} else {
									let t205: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
									let t206: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
									let t207 = cat_w(lo(t205), lo(t206));
									let t208 = splat64(x0b as usize as u64) + t207;
									let t209 = cat_w(lo(t208), hi(t208));
									t200 = icf0024cbfeca44f8(l, lid0, t197, t209, t128);
								}
								let t210: R<4>;
								let t211 = bits(&t197);
								if t211.count_ones() <= 2 {
									let t212 = words4(t199);
									let t213 = words2(t200);
									let mut t214 = [0u32; 16];
									let mut t215 = t211;
									while t215 != 0 {
										let j = t215.trailing_zeros() as usize;
										t215 &= t215 - 1;
										let t216 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t212[8 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8, t213[j]);
										let t217: u64 = t216 as usize as u64;
										t214[j] = t217 as u32;
										t214[8 + j] = (t217 >> 32) as u32;
									}
									t210 = regs4(t214);
								} else {
									t210 = i36d67f34075042e9(l, lid0, t197, t199, t200);
								}
								x7 = t210;
								let t218 = addrs_w(x7, t197);
								let t219 = ne64(x7, splat64(0u64));
								let t220 = t197 & t219;
								if any(&t220) {
									let t221: R<4>;
									let t222 = bits(&t220);
									if t222.count_ones() <= 2 {
										let mut t223 = [0u32; 16];
										let mut t224 = t222;
										while t224 != 0 {
											let j = t224.trailing_zeros() as usize;
											t224 &= t224 - 1;
											let t225 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t226: u64 = t225 as u64;
											t223[j] = t226 as u32;
											t223[8 + j] = (t226 >> 32) as u32;
										}
										t221 = regs4(t223);
									} else {
										let t227: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
										let t228: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
										let t229 = cat_w(lo(t227), lo(t228));
										let t230 = splat64(x0b as usize as u64) + t229;
										let t231 = cat_w(lo(t230), hi(t230));
										t221 = i67f0783701390ef3(l, lid0, t220, t231, 0u32);
									}
									let t232 = i581794477f5ef7a3(l, lid0, t220, x7, t221);
									let t233 = ix_on(t220, t6);
									let t234 = ld_u32((t232.as_ptr() as *const u8) as *const u8, t233, 8);
									x8_0 = bsl_r(t220, t234, x8_0);
									let t235 = ix_on(t220, t6);
									let t236 = ld_u32((t232.as_ptr() as *const u8).wrapping_add(4) as *const u8, t235, 8);
									x8_4 = bsl_r(t220, t236, x8_4);
									let t237 = splat(5u32);
									let t238 = words2(t0);
									stj_u32(t220, t237, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t238[j] as usize * 200));
									let t239 = x7 + splat64(136u64);
									let t240: [usize; 8] = core::array::from_fn(|j| t218[j].wrapping_add(136u64 as u64 as usize));
									let t241 = ix_on(t220, t6);
									let t242 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t241, 80);
									let t243 = t239 - t242;
									let t244: u64 = 1i64 as u64;
									let t245 = splat(t244 as u32);
									let t246 = splat((t244 >> 32) as u32);
									let (mut t247xl, mut t247xh, mut t247yl, mut t247yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t247xl.as_mut_ptr().add(0), t243[0]); vst1q_u32(t247xh.as_mut_ptr().add(0), t243[2]); vst1q_u32(t247yl.as_mut_ptr().add(0), t245[0]); vst1q_u32(t247yh.as_mut_ptr().add(0), t246[0]);
									vst1q_u32(t247xl.as_mut_ptr().add(4), t243[1]); vst1q_u32(t247xh.as_mut_ptr().add(4), t243[3]); vst1q_u32(t247yl.as_mut_ptr().add(4), t245[1]); vst1q_u32(t247yh.as_mut_ptr().add(4), t246[1]);
									for j in 0..8 { let q = (((t247xh[j] as u64) << 32 | t247xl[j] as u64) as i64).checked_div(((t247yh[j] as u64) << 32 | t247yl[j] as u64) as i64).unwrap_or(0) as u64; t247xl[j] = q as u32; t247xh[j] = (q >> 32) as u32; }
									let t248: R<2> = R([vld1q_u32(t247xl.as_ptr().add(0)), vld1q_u32(t247xl.as_ptr().add(4))]);
									let t249: R<2> = R([vld1q_u32(t247xh.as_ptr().add(0)), vld1q_u32(t247xh.as_ptr().add(4))]);
									let t250 = cat_w(t248, t249);
									let t251: R<2> = lo(t250);
									let t252 = words2(t0);
									stj_u32(t220, t251, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t252[j] as usize * 200));
									let t253 = words2(t0);
									stj_u32(t220, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t253[j] as usize * 200));
									let t254 = words2(t0);
									stj_u32(t220, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t254[j] as usize * 200));
									live = live & !t220;
								}
							}
							let t255: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t182[r])));
							if any(&t255) {
								x9 = 0u32;
								let t256: R<2>;
								let t257 = bits(&t255);
								if t257.count_ones() <= 2 {
									let mut t258 = [0u32; 8];
									let mut t259 = t257;
									while t259 != 0 {
										let j = t259.trailing_zeros() as usize;
										t259 &= t259 - 1;
										let t260: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t261 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t260);
										t258[j] = t261;
									}
									t256 = regs2(t258);
								} else {
									t256 = if0d8b5b59f0be40f(l, lid0, t255, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t256;
								let mut t262 = t255;
								loop {
									let t263 = splat(x9);
									let t264 = clt_r(t263, x10);
									t262 = t262 & t264;
									if !any(&t262) { break; }
									let mut t265 = Z2;
									let t266: R<4>;
									let t267 = bits(&t262);
									if t267.count_ones() <= 2 {
										let mut t268 = [0u32; 16];
										let mut t269 = t267;
										while t269 != 0 {
											let j = t269.trailing_zeros() as usize;
											t269 &= t269 - 1;
											let t270: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t271 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t270, x9);
											let t272: u64 = t271 as usize as u64;
											t268[j] = t272 as u32;
											t268[8 + j] = (t272 >> 32) as u32;
										}
										t266 = regs4(t268);
									} else {
										t266 = ia40b53429d39a233(l, lid0, t262, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t266;
									let t273 = addrs_w(x11, t262);
									let t274 = x11 + splat64(0u64);
									let t275: [usize; 8] = core::array::from_fn(|j| t273[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t275[j] as *const u8) as *const u8);
									let t276 = x11 + splat64(4u64);
									let t277: [usize; 8] = core::array::from_fn(|j| t273[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t277[j] as *const u8) as *const u8);
									let t278: R<2>;
									if ((x6) == (0u32)) {
										let t279 = ceq_r(x13, t16);
										let t280 = t262 & t279;
										let mut t281: R<2> = t279;
										if any(&t280) {
											let t282 = ix_on(t280, t0);
											let t283 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t282, 200);
											let t284 = cge_r(x12, t283);
											t281 = bsl_r(t280, t284, t281);
										}
										t278 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t281[r])));
									} else {
										let t285 = ceq_r(x13, t128);
										let t286 = t262 & t285;
										let mut t287: R<2> = t285;
										if any(&t286) {
											let t288 = ix_on(t286, t0);
											let t289 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t288, 200);
											let t290 = ceq_r(x12, t289);
											t287 = bsl_r(t286, t290, t287);
										}
										t278 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t287[r])));
									}
									x14 = tst_r(t278, t278);
									x15 = 0u32;
									let mut t291 = t262;
									loop {
										let t292 = ix_on(t291, t0);
										let t293 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t292, 200);
										let t294 = splat(x15);
										let t295 = clt_r(t294, t293);
										let t296 = t295 & x14;
										t291 = t291 & t296;
										if !any(&t291) { break; }
										let t297: R<2>;
										let t298 = bits(&t291);
										if t298.count_ones() <= 2 {
											let t299 = words4(x11);
											let mut t300 = [0u32; 8];
											let mut t301 = t298;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, x15);
												t300[j] = t302;
											}
											t297 = regs2(t300);
										} else {
											let t303 = splat(x15);
											t297 = ifb0d6a70d95b3f3a(l, lid0, t291, x11, t303);
										}
										let t304: R<2>;
										let t305 = bits(&t291);
										if t305.count_ones() <= 2 {
											let mut t306 = [0u32; 8];
											let mut t307 = t305;
											while t307 != 0 {
												let j = t307.trailing_zeros() as usize;
												t307 &= t307 - 1;
												let t308 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t306[j] = t308;
											}
											t304 = regs2(t306);
										} else {
											let t309: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
											let t310: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
											let t311 = cat_w(lo(t309), lo(t310));
											let t312 = splat64(x0b as usize as u64) + t311;
											let t313 = cat_w(lo(t312), hi(t312));
											let t314 = splat(x15);
											t304 = icf0024cbfeca44f8(l, lid0, t291, t313, t314);
										}
										let t315 = ceq_r(t297, t304);
										x14 = bsl_r(t291, t315, x14);
										let t316 = t291 & live;
										let t317 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t318 = !x14;
									let t319 = t262 & t318;
									if any(&t319) {
										t265 = t265 | t319;
									}
									let t320: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t262[r], live[r]), t265[r])));
									if any(&t320) {
										if ((x6) == (0u32)) {
											let t321 = splat(4u32);
											let t322 = words2(t0);
											stj_u32(t320, t321, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t322[j] as usize * 200));
											let t323: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
											let t324: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
											let t325 = cat_w(lo(t323), lo(t324));
											let t326 = splat64(x0b as usize as u64) + t325;
											let t327 = cat_w(lo(t326), hi(t326));
											i2c1eae1c0b8c0baf(l, lid0, t320, t327, x11);
											live = live & !t320;
										}
										let t328: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t320[r], live[r]), t265[r])));
										if any(&t328) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t329 = t328;
											loop {
												let t330 = ix_on(t329, t0);
												let t331 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t330, 200);
												let t332 = splat(x17);
												let t333 = clt_r(t332, t331);
												t329 = t329 & t333;
												if !any(&t329) { break; }
												let t334 = ix_on(t329, t6);
												let t335 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t334, 80);
												let t336: R<4>;
												let t337 = bits(&t329);
												if t337.count_ones() <= 2 {
													let mut t338 = [0u32; 16];
													let mut t339 = t337;
													while t339 != 0 {
														let j = t339.trailing_zeros() as usize;
														t339 &= t339 - 1;
														let t340 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t341: u64 = t340 as u64;
														t338[j] = t341 as u32;
														t338[8 + j] = (t341 >> 32) as u32;
													}
													t336 = regs4(t338);
												} else {
													let t342: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
													let t343: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
													let t344 = cat_w(lo(t342), lo(t343));
													let t345 = splat64(x0b as usize as u64) + t344;
													let t346 = cat_w(lo(t345), hi(t345));
													t336 = i67f0783701390ef3(l, lid0, t329, t346, x17);
												}
												let t347: R<4>;
												let t348 = bits(&t329);
												if t348.count_ones() <= 2 {
													let t349 = words4(t335);
													let t350 = words4(x16);
													let t351 = words4(t336);
													let mut t352 = [0u32; 16];
													let mut t353 = t348;
													while t353 != 0 {
														let j = t353.trailing_zeros() as usize;
														t353 &= t353 - 1;
														let t354 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t349[8 + j] as u64) << 32 | t349[j] as u64) as usize as *const u8, 0u32, (t350[8 + j] as u64) << 32 | t350[j] as u64, (t351[8 + j] as u64) << 32 | t351[j] as u64);
														let t355: u64 = t354;
														t352[j] = t355 as u32;
														t352[8 + j] = (t355 >> 32) as u32;
													}
													t347 = regs4(t352);
												} else {
													t347 = icc0936314fd6ce59(l, lid0, t329, t335, 0u32, x16, t336);
												}
												x16 = bsl_w(t329, t347, x16);
												let t356 = t329 & live;
												let t357 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t358 = ix_on(t328, t6);
											let t359 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t358, 80);
											let t360: R<4>;
											let t361 = bits(&t328);
											if t361.count_ones() <= 2 {
												let t362 = words4(t359);
												let t363 = words4(x16);
												let mut t364 = [0u32; 16];
												let mut t365 = t361;
												while t365 != 0 {
													let j = t365.trailing_zeros() as usize;
													t365 &= t365 - 1;
													let t366 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t362[8 + j] as u64) << 32 | t362[j] as u64) as usize as *const u8, 0u32, x9, (t363[8 + j] as u64) << 32 | t363[j] as u64);
													let t367: u64 = t366;
													t364[j] = t367 as u32;
													t364[8 + j] = (t367 >> 32) as u32;
												}
												t360 = regs4(t364);
											} else {
												t360 = i121ee0d20bc50bf1(l, lid0, t328, t359, 0u32, x9, x16);
											}
											x18 = t360;
											let t368 = splat(1u32);
											let t369 = words2(t0);
											stj_u32(t328, t368, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t369[j] as usize * 200));
											let t370 = splat(x9);
											let t371 = words2(t0);
											stj_u32(t328, t370, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t371[j] as usize * 200));
											let t372 = shr64(x18, 32u64 as u32);
											let t373: R<2> = lo(t372);
											let t374 = words2(t0);
											stj_u32(t328, t373, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t374[j] as usize * 200));
											let t375 = ix_on(t328, t0);
											let t376 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t375, 200);
											let t377: R<2> = lo(x18);
											let t378 = t376 + t377;
											let t379 = words2(t0);
											stj_u32(t328, t378, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t379[j] as usize * 200));
											live = live & !t328;
										}
									}
									let t380 = t262 & live;
									let t381 = x9;
									x9 = x9.wrapping_add(1u32);
									t262 = t262 & live;
								}
							}
							let t382 = t178 & live;
							let t383 = x6;
							x6 = x6.wrapping_add(1u32);
							t178 = t178 & live;
						}
						if any(&live) {
							let t384 = ceq_r(x5, t128);
							let t385 = live & t384;
							{
								live = live & !t385;
							}
							if any(&live) {
								let t386 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t386, 80);
								let t387 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t387, 80);
								let mut t388 = live;
								loop {
									let t389 = clt_r(x19, x20);
									t388 = t388 & t389;
									if !any(&t388) { break; }
									let t390 = x19 + x20;
									x21 = R(core::array::from_fn(|r| vshlq_u32(t390[r], vdupq_n_s32(-1))));
									let t391: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
									let t392: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
									let t393 = cat_w(lo(t391), lo(t392));
									let t394 = splat64(x0b as usize as u64) + t393;
									let t395 = cat_w(lo(t394), hi(t394));
									let t396 = ic7cfba02c40bfdae(l, lid0, t388, t395, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t397 = splat(0i32 as u32);
									let t398: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t396[r]), vreinterpretq_s32_u32(t397[r]))));
									let t399 = t388 & t398;
									{
										let t400 = splat(1u32);
										let t401 = x21 + t400;
										x19 = bsl_r(t399, t401, x19);
									}
									let t402 = t388 & !t398;
									{
										x20 = bsl_r(t402, x21, x20);
									}
								}
								let t403 = words2(t0);
								stj_u32(live, t128, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t403[j] as usize * 200));
								let t404 = words2(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words2(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t405[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `state_layers`.
pub(super) unsafe fn i442181224e1dc581(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = x1;
	loop {
		let mut t0: bool = x4 != 4294967295u32;
		if t0 {
			t0 = x3 < 65u32;
		}
		if !t0 { break; }
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
		let t2 = i73e42819266dde6d(l, lid0, splat(u32::MAX), arg0, x4);
		if true { core::ptr::copy(t2.as_ptr(), x2.wrapping_add((t1 as u64).wrapping_mul(80u64) as usize) as *mut u8, 80); }
		x4 = (x2.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(80u64) as usize).wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x3;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i442736a7501b38d7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = x1;
		return res;
	}
	let t3 = splat(1u32);
	let t4 = ceq_r(x0, t3);
	let t5 = t4 & live;
	if any(&t5) {
		res = sar64(x1, 18i64 as u32);
		return res;
	}
	let t6 = splat(2u32);
	let t7 = ceq_r(x0, t6);
	let t8 = t7 & live;
	if any(&t8) {
		res = x1 & splat64(x3 as u64);
		return res;
	}
	let t9 = splat(3u32);
	let t10 = ceq_r(x0, t9);
	let t11 = t10 & live;
	if any(&t11) {
		res = x1 - x2;
		return res;
	}
	let t12 = splat(4u32);
	let t13 = ceq_r(x0, t12);
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = sar64(x1, 18i64 as u32);
		let t16 = sar64(x2, 18i64 as u32);
		res = t15 - t16;
		return res;
	}
	let t17 = x1 & splat64(x3 as u64);
	let t18 = x2 & splat64(x3 as u64);
	res = t17 - t18;
	return res;
}

/// `anti_rows_anti_items_inner`.
pub(super) unsafe fn i4427d85e1eaca71e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6174a72d52e355fc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6174a72d52e355fc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i44bcac3094328b84(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9b8a89e6882b2313(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i44c231b308580042(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i53c6808f93654530(l, lid0, t1, x0, t2);
	}
}

/// `wv_list`.
pub(super) unsafe fn i44c9d32aa4862b75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x2;
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3 = t2 + t1;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `span_set`.
pub(super) unsafe fn i44cba45c1a449cc7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x1 & (!x4.wrapping_sub(1u32))) as i64;
	let t0: i32;
	if ((x3) == (0u32)) {
		t0 = 0i32;
	} else {
		t0 = (x2 as i64).wrapping_sub(x5).checked_div(x4 as i64).unwrap_or(0) as i32;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut i32).write_unaligned(t0);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x3);
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i45359ba2581b44fa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z2; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = x8 * t2;
	let t3 = splat(x10);
	x12 = t3 + x11;
	x13 = x5;
	let t4 = splat(120u32);
	x14 = x13 * t4;
	x15 = x12 + x14;
	let t5 = splat(40u32);
	let t6 = x15 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = x15 + t5;
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = x18 & t9;
	let t10 = splat(4u32);
	x20 = x17 * t10;
	x21 = x19 + x20;
	x22 = x6;
	x23 = x22 * t10;
	x24 = x21 + x23;
	let t11: R<2> = lo(x24);
	let t12 = x0 + cat_w(t11, Z2);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i45687c8a530cd5f2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_alive`.
pub(super) unsafe fn i456c95713523fd2f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 200);
	let t3: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t2[r])));
	let t4 = live & t3;
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 200);
		x2 = x1 - t7;
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 200);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0a4d444644e35857(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t10 = regs2(t14);
		} else {
			t10 = ic2cfa652d24348c0(l, lid0, live, t9, x2);
		}
		let t17 = live & t10;
		let mut t18: R<2> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 200);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words4(t20);
				let t24 = words2(x2);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = t27 as u32;
				}
				t21 = regs2(t25);
			} else {
				t21 = i3cb15ad2945a3dbc(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t21[r]), vreinterpretq_s32_u32(t28[r]))));
			t18 = bsl_r(t17, t29, t18);
		}
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `po_drawn`.
pub(super) unsafe fn i45a3b1fa6d0b1a77(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u64, x3: R<2>) {
	let mut x5: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let [mut x4, mut x6] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	ie8d03947708eac90(l, lid0, live, x0, x1);
	let t0: R<2> = lo(x3);
	let t1 = cat_w(t0, Z2) * splat64(11400714819323198485u64);
	x4 = splat64(x2) ^ t1;
	x5 = 63u32;
	loop {
		if !(x5 >= 1u32) { break; }
		x4 = x4 + splat64(11400714819323198485u64);
		x6 = x4;
		let t2 = shr64(x6, 30u64 as u32);
		let t3 = x6 ^ t2;
		x6 = t3 * splat64(13787848793156543929u64);
		let t4 = shr64(x6, 27u64 as u32);
		let t5 = x6 ^ t4;
		x6 = t5 * splat64(10723151780598845931u64);
		let t6 = shr64(x6, 31u64 as u32);
		x6 = x6 ^ t6;
		let t7: u64 = x5.wrapping_add(1u32) as u64;
		let t8 = splat(t7 as u32);
		let t9 = splat((t7 >> 32) as u32);
		let (mut t10xl, mut t10xh, mut t10yl, mut t10yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t10xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t10xh.as_mut_ptr().add(0), x6[2]); vst1q_u32(t10yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t10yh.as_mut_ptr().add(0), t9[0]);
		vst1q_u32(t10xl.as_mut_ptr().add(4), x6[1]); vst1q_u32(t10xh.as_mut_ptr().add(4), x6[3]); vst1q_u32(t10yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t10yh.as_mut_ptr().add(4), t9[1]);
		for j in 0..8 { let q = (((t10xh[j] as u64) << 32 | t10xl[j] as u64) as u64).checked_rem(((t10yh[j] as u64) << 32 | t10yl[j] as u64) as u64).unwrap_or(0) as u64; t10xl[j] = q as u32; t10xh[j] = (q >> 32) as u32; }
		let t11: R<2> = R([vld1q_u32(t10xl.as_ptr().add(0)), vld1q_u32(t10xl.as_ptr().add(4))]);
		let t12: R<2> = R([vld1q_u32(t10xh.as_ptr().add(0)), vld1q_u32(t10xh.as_ptr().add(4))]);
		let t13 = cat_w(t11, t12);
		x7 = lo(t13);
		let t14 = splat(24u32);
		let t15 = x1 + t14;
		let t16 = splat(x5);
		let t17 = t15 + t16;
		let t18 = ix_on(live, t17);
		x8 = ld_u8(x0 as *const u8, t18, 1);
		let t19 = x1 + t14;
		let t20 = t19 + x7;
		let t21 = ix_on(live, t20);
		let t22 = ld_u8(x0 as *const u8, t21, 1);
		let t23 = x1 + t14;
		let t24 = splat(x5);
		let t25 = t23 + t24;
		let t26 = words2(t25);
		stj_u8(live, t22, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
		let t27 = x1 + t14;
		let t28 = t27 + x7;
		let t29 = words2(t28);
		stj_u8(live, x8, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = x5;
		x5 = x5.wrapping_sub(1u32);
	}
}

/// `ukl_ctz64`.
#[inline]
pub(super) unsafe fn i45d40a537f1db57c(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u64)) {
		t0 = 64u32;
	} else {
		t0 = 63u32.wrapping_sub((((x0 & 0u64.wrapping_sub(x0)) as u64).leading_zeros() as u64) as u32);
	}
	res = t0;
	return res;
}

/// `consolidate_encplan_items_n`.
pub(super) unsafe fn i45e4d7c979133a5b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `delta_runs_shape_like`.
pub(super) unsafe fn i45fa684c90fd0cc6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `wv_run_key`.
pub(super) unsafe fn i46519e16805ecbb3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x4 = ife986f66a3317ca9(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<2>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14 = clt_r(t13, t6);
		let t15 = t14 & x5;
		t3 = t3 & t15;
		if !any(&t3) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))));
		let t17 = splat(1u32);
		let t18 = t16 & t17;
		let t19 = Z2;
		let t20 = cne_r(t18, t19);
		let t21 = t3 & t20;
		if any(&t21) {
			let t22: R<4>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x2);
				let t25 = words2(x3);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = regs4(t26);
			} else {
				let t30 = splat(x6);
				t22 = i1c5ec8f209decd30(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<2>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = words2(x1);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i810d499c41928af9(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat(x6);
				t31 = ia1359a0fdae0f49b(l, lid0, t21, x1, t37);
			}
			let t38 = i2b68f9dc0741a3a9(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = bsl_r(t21, t39, x5);
		}
		let t40 = t3 & live;
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

