//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_get`.
pub(super) unsafe fn ib124984319f09d93(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	i1138100ff4ca0f4d(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t27 = regs4(t32);
			} else {
				t27 = i70f3ea17705bc53e(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t36 = ix_on(live, t0);
			let t37 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t36, 80);
			let t38 = splat(2u32);
			let t39 = ceq_r(t37, t38);
			let mut t40 = Z4;
			let t41 = live & t39;
			let t42 = live & !t39;
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 80);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47 = x1 - t46;
				let t48: R<4>;
				let t49 = bits(&t41);
				if t49.count_ones() <= 2 {
					let t50 = words4(t44);
					let t51 = words2(t47);
					let t52 = words2(x2);
					let mut t53 = [0u32; 16];
					let mut t54 = t49;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, t51[j], t52[j]);
						let t56: u64 = t55 as u64;
						t53[j] = t56 as u32;
						t53[8 + j] = (t56 >> 32) as u32;
					}
					t48 = regs4(t53);
				} else {
					t48 = i80d994ca27dbd6c7(l, lid0, t41, t44, t47, x2);
				}
				t40 = bsl_w(t41, t48, t40);
			}
			if any(&t42) {
				let t57 = ix_on(t42, t0);
				let t58 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t57, 80);
				let t59 = ix_on(t42, t0);
				let t60 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t59, 80);
				let t61 = x1 - t60;
				let t62: R<4>;
				let t63 = bits(&t42);
				if t63.count_ones() <= 2 {
					let t64 = words4(t58);
					let t65 = words2(t61);
					let t66 = words2(x2);
					let mut t67 = [0u32; 16];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
						let t70: u64 = t69 as u64;
						t67[j] = t70 as u32;
						t67[8 + j] = (t70 >> 32) as u32;
					}
					t62 = regs4(t67);
				} else {
					t62 = i65892bd76409583f(l, lid0, t42, t58, t61, x2);
				}
				t40 = bsl_w(t42, t62, t40);
			}
			res = bsl_w(live, t40, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn ib161abb0e61ee47a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `own_len`.
pub(super) unsafe fn ib16f688a6798d770(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 472);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 472);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 472);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 472);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words4(t12);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = if7097fcf22841b78(l, lid0, t6, t12, t14);
		}
		t4 = bsl_r(t6, t15, t4);
	}
	res = t4;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn ib1aa4692930c7f40(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i44cba45c1a449cc7(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `st_counted`.
pub(super) unsafe fn ib20786128e90e4c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(16777216u32);
	let t6 = t4 & t5;
	let t7 = Z2;
	res = cne_r(t6, t7);
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn ib229eac83ece5ecb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn ib292552018c62f21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i37de4d65f9a48ba9(l, lid0, live, x0, x2);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	res = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	return res;
}

/// `ic_get`.
pub(super) unsafe fn ib2eedb7de6deb8a6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z2; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8 = ceq_r(x2, t7);
	let t9 = t8 & live;
	if any(&t9) {
		let t10 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t11: R<2> = lo(x1);
		let t12: R<2> = lo(x3);
		let t13 = cat_w(t11, Z2) * cat_w(t12, Z2);
		let t14 = i8f3062660cf2841b(l, lid0, live, x3);
		let t15 = if686c342a652ee2a(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17 = ceq_r(x2, t16);
	let t18 = t17 & live;
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		let mut t20 = live;
		loop {
			let t21 = x7 - x6;
			let t22 = cgt_r(t21, t7);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32(-1))));
			let t24: R<2>;
			let t25 = bits(&t20);
			if t25.count_ones() <= 2 {
				let t26 = words4(x0);
				let t27 = words2(x8);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ia8b423c11546ccb5(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = id3dcf45f96c227e1(l, lid0, t20, x0, x8);
			}
			let t31 = cle_r(t24, x1);
			let t32 = t20 & t31;
			{
				x6 = bsl_r(t32, x8, x6);
			}
			let t33 = t20 & !t31;
			{
				x7 = bsl_r(t33, x8, x7);
			}
		}
		let t34 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t35: R<2> = lo(x6);
		let t36: R<2> = lo(x3);
		let t37 = cat_w(t35, Z2) * cat_w(t36, Z2);
		let t38 = i8f3062660cf2841b(l, lid0, live, x3);
		let t39 = if686c342a652ee2a(l, lid0, live, t34, t37, t38);
		res = x5 + t39;
		return res;
	}
	let t40 = splat(3u32);
	let t41 = ceq_r(x2, t40);
	let t42 = t41 & live;
	if any(&t42) {
		let t43 = ceq_r(x3, t4);
		let mut t44 = Z4;
		let t45 = live & t43;
		let t46 = live & !t43;
		{
			let t47 = splat64(0u64);
			t44 = bsl_w(t45, t47, t44);
		}
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words4(x0);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8);
					let t54: u64 = t53 as usize as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t48 = regs4(t51);
			} else {
				t48 = i6a77f5b9a2577c76(l, lid0, t46, x0);
			}
			let t55: R<2> = lo(x1);
			let t56: R<2> = lo(x3);
			let t57 = cat_w(t55, Z2) * cat_w(t56, Z2);
			let t58: R<4>;
			let t59 = bits(&t46);
			if t59.count_ones() <= 2 {
				let t60 = words2(x3);
				let mut t61 = [0u32; 16];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t60[j]);
					let t64: u64 = t63;
					t61[j] = t64 as u32;
					t61[8 + j] = (t64 >> 32) as u32;
				}
				t58 = regs4(t61);
			} else {
				t58 = i8f3062660cf2841b(l, lid0, t46, x3);
			}
			let t65: R<4>;
			let t66 = bits(&t46);
			if t66.count_ones() <= 2 {
				let t67 = words4(t48);
				let t68 = words4(t57);
				let t69 = words4(t58);
				let mut t70 = [0u32; 16];
				let mut t71 = t66;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, (t68[8 + j] as u64) << 32 | t68[j] as u64, (t69[8 + j] as u64) << 32 | t69[j] as u64);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t65 = regs4(t70);
			} else {
				t65 = if686c342a652ee2a(l, lid0, t46, t48, t57, t58);
			}
			t44 = bsl_w(t46, t65, t44);
		}
		x9 = t44;
		let t74 = x0 + splat64(32u64);
		let t75 = lda_u64(t74, live);
		let t76 = i3a0e1f38775a9b72(l, lid0, live, x1, t75);
		let t77 = x5 + t76;
		let t78 = x0 + splat64(40u64);
		let t79 = lda_u64(t78, live);
		let t80 = t77 + t79;
		res = t80 + x9;
		return res;
	}
	let t81 = splat(4u32);
	let t82 = ceq_r(x2, t81);
	let t83 = t82 & live;
	if any(&t83) {
		x10 = i33587c85458ef7c7(l, lid0, live, x0);
		let t84 = addrs_w(x10, live);
		x11 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
		let t85 = x0 + splat64(16u64);
		let t86 = lda_u32(t85, live);
		let t87 = cat_w(lo(t86), Z2);
		let t88 = i7a07396f215cbf07(l, lid0, live, t87, x3);
		x12 = t88 * splat64(64u64);
		let t89: R<2> = lo(x11);
		let t90: R<2> = lo(x3);
		let t91 = cat_w(t89, Z2) * cat_w(t90, Z2);
		let t92 = i8f3062660cf2841b(l, lid0, live, x3);
		x13 = if686c342a652ee2a(l, lid0, live, x10, t91, t92);
		let t93: R<2> = lo(x11);
		let t94: R<2> = lo(x4);
		let t95 = cat_w(t93, Z2) * cat_w(t94, Z2);
		let t96 = x12 + t95;
		let t97 = i8f3062660cf2841b(l, lid0, live, x4);
		x14 = if686c342a652ee2a(l, lid0, live, x10, t96, t97);
		let t98 = splat(127u32);
		x15 = lo(x14) & t98;
		let t99 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t100 = shr64(x14, 7u64 as u32);
		let t101 = x1 & t98;
		let t102: R<2> = lo(t101);
		let t103: R<2> = lo(x15);
		let t104 = cat_w(t102, Z2) * cat_w(t103, Z2);
		let t105 = t100 + t104;
		let t106 = i8f3062660cf2841b(l, lid0, live, x15);
		x16 = if686c342a652ee2a(l, lid0, live, t99, t105, t106);
		let t107 = x5 + x13;
		res = t107 + x16;
		return res;
	}
	let t108 = i6a77f5b9a2577c76(l, lid0, live, x0);
	let t109: R<2> = lo(x1);
	let t110: R<2> = lo(x4);
	let t111 = cat_w(t109, Z2) * cat_w(t110, Z2);
	let t112 = i8f3062660cf2841b(l, lid0, live, x4);
	x17 = if686c342a652ee2a(l, lid0, live, t108, t111, t112);
	let t113 = i33587c85458ef7c7(l, lid0, live, x0);
	let t114: R<2> = lo(x3);
	let t115 = x17 * cat_w(t114, Z2);
	let t116 = i8f3062660cf2841b(l, lid0, live, x3);
	let t117 = if686c342a652ee2a(l, lid0, live, t113, t115, t116);
	res = x5 + t117;
	return res;
}

/// `consolidate_xpasses_again_inner`.
pub(super) unsafe fn ib2f24c0d0f416e9d(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			x29 = 0u32;
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<2>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = regs2(t10);
						t7 = t8;
					}
					let t13 = t7 & live;
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<2>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i296b2c16f3313761(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = regs2(t18);
					x32 = t16;
					let mut t25 = Z2;
					let t26 = live & x32;
					let t27 = live & !x32;
					{
						let t28 = splat(1u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						t25 = bsl_r(t27, t2, t25);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t25)[j]);
					}
					let t30 = x32 & live;
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z2;
					let t32 = live & x32;
					let t33 = live & !x32;
					if any(&t32) {
						let t34: R<2>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i311a871372586d85(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = regs2(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i311a871372586d85(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = bsl_r(t32, t34, t31);
					}
					{
						t31 = bsl_r(t33, t2, t31);
					}
					let t48 = bits(&live);
					let t49 = words2(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `rr_lang_name`.
pub(super) unsafe fn ib316ba7b47acd3cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `runs_same`.
pub(super) unsafe fn ib31cdc434f95ab52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = i61236e0dd72aa90f(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x1);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], x3);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			let t11 = splat(x3);
			t3 = i1c5ec8f209decd30(l, lid0, t0, x0, x1, t11);
		}
		let t12: R<4>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = words4(x0);
			let t15 = words2(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], x3);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t12 = regs4(t16);
		} else {
			let t20 = splat(x3);
			t12 = i1c5ec8f209decd30(l, lid0, t0, x0, x2, t20);
		}
		let t21 = ne64(t3, t12);
		let t22 = t0 & t21;
		{
			let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t22, t23, res);
			live = live & !t22;
		}
		let t24 = t0 & live;
		let t25 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t26, res);
		live = live & !live;
	}
	res
}

/// `merge_sort_items_n`.
pub(super) unsafe fn ib34174062141f8f5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ie82d2895d196dabe(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `wv_live`.
pub(super) unsafe fn ib37383fc6b69d8a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if ((x1) <= (1u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (2u32)) {
		let t0 = i32e2c8b767796e8d(l, lid0, live, x0, x2);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		let mut t4: R<2> = t2;
		if any(&t3) {
			let t5: R<2>;
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), x0, x2);
					t7[j] = vgetq_lane_u32::<0>(t9[0]);
				}
				t5 = regs2(t7);
			} else {
				t5 = i2a29073c356d3a68(l, lid0, t3, x0, x2);
			}
			let t10 = splat(4294967295u32);
			let t11 = cne_r(t5, t10);
			t4 = bsl_r(t3, t11, t4);
		}
		res = t4;
		return res;
	}
	if ((x1) == (3u32)) {
		let t12 = i129c2c408ae6394c(l, lid0, live, x0, x2);
		let t13 = live & t12;
		let mut t14: R<2> = t12;
		if any(&t13) {
			let t15: R<2>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let mut t17 = [0u32; 8];
				let mut t18 = t16;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), x0, x2);
					t17[j] = vgetq_lane_u32::<0>(t19[0]);
				}
				t15 = regs2(t17);
			} else {
				t15 = i2a29073c356d3a68(l, lid0, t13, x0, x2);
			}
			let t20 = splat(4294967295u32);
			let t21 = cne_r(t15, t20);
			t14 = bsl_r(t13, t21, t14);
		}
		res = t14;
		return res;
	}
	if ((x1) == (4u32)) {
		let t22 = i70eaec09a0f80a70(l, lid0, live, x0, x2);
		res = splat(if t22 != 0u32 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (5u32)) {
		x3 = splat64(0i64 as u64);
		let t23 = splat64(x0 as usize as u64);
		let t24 = splat(x2);
		let t25 = i1dc5c459407e1b9f(l, lid0, live, t23, t24, &mut x3);
		let t26 = live & !t25;
		let mut t27: R<2> = t25;
		if any(&t26) {
			let t28: R<2>;
			let t29 = bits(&t26);
			if t29.count_ones() <= 2 {
				let mut t30 = [0u32; 8];
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t33 = icc38ce688d6811bb(l, lid0, x0, x2, t32);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t28 = regs2(t30);
			} else {
				let t34 = splat64(x0 as usize as u64);
				let t35 = splat(x2);
				let t36 = iota(0u32);
				let t37: R<2> = R(core::array::from_fn(|r| vmulq_u32(t36[r], vdupq_n_u32(24))));
				let t38: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t36[r], vdupq_n_u32(24))));
				let t39 = cat_w(lo(t37), lo(t38));
				let t40 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t39;
				let t41 = cat_w(lo(t40), hi(t40));
				t28 = id33238ee3e7891a8(l, lid0, t26, t34, t35, t41);
			}
			t27 = bsl_r(t26, t28, t27);
		}
		res = t27;
		return res;
	}
	res = splat(if x2 == 0u32 { u32::MAX } else { 0 });
	return res;
}

/// `sk_add_shared`.
pub(super) unsafe fn ib383a63efe7cb8f2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let [mut x2, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x2 = i240da1b3e1e8dac1(l, lid0, live, x1);
	x3 = id3920262b53e903a(l, lid0, live, x2);
	x4 = i8b3aaeb0fcce181b(l, lid0, live, x2);
	i638372025667e0ec(l, lid0, live, x0, x3, x4);
	let t0 = ice2ec0769c6f4f4a(l, lid0, live, x2);
	let t1 = i9d70ab63abee4082(l, lid0, live, x2);
	id0ad24a6b4604a55(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = ib0878767ac240d2f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		id0ad24a6b4604a55(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t5 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 8>(x0.wrapping_add(2384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(words2(t4))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	x5 = cat_w(lo(t5), Z2);
	let t6 = splat64(2u64) * x5;
	res = t6 + splat64(1u64);
	return res;
}

/// `px_hash_row`.
pub(super) unsafe fn ib3a03386339d061d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i6f40dc79b0e1cf37(l, lid0, live, x0, x1, x5);
			x4 = if3e6ac3194b83575(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `wave_semi_scan_items_n`.
#[inline]
pub(super) unsafe fn ib3f9418e2d181a59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `delta_sort_items`.
pub(super) unsafe fn ib3fd310d2b406559(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2 = clt_r(t1, x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x2, t3);
	}
	{
		let t6 = Z2;
		t3 = bsl_r(t5, t6, t3);
	}
	res = t3;
	return res;
}

/// `sha_rotr`.
#[inline]
pub(super) unsafe fn ib41799186c05285a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))));
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))));
	res = t0 | t1;
	return res;
}

/// `wv_known`.
pub(super) unsafe fn ib45829c242896b34(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 2u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x2 == 5u32;
	}
	res = t1;
	return res;
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn ib462afd10b1677ce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_204);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `chains_count_items_inner`.
pub(super) unsafe fn ib4923df26a53366d(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i63869b216454d88f(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i63869b216454d88f(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `member_kill`.
pub(super) unsafe fn ib49e9ef1403aabd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t2[r])));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<2>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			t9 = ied1a1717c6a5b3c8(l, lid0, t4, t8);
		}
		let t15 = t9 + x2;
		let t16: R<4>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = words4(t6);
			let t19 = words2(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t16 = regs4(t20);
		} else {
			let t24 = splat(1u32);
			t16 = i70f3ea17705bc53e(l, lid0, t4, t6, t15, t24);
		}
		let t25: R<2> = lo(t16);
		res = bsl_r(t4, t25, res);
		live = live & !t4;
	}
	if any(&live) {
		let t26 = ix_on(live, t0);
		let t27 = ld_u64(x1b as *const u8, t26, 80);
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i4fc286ca9408d7c3(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
			}
			t28 = regs2(t32);
		} else {
			t28 = i3f10a85f9e4b6604(l, lid0, live, t27, x2);
		}
		let t35 = !t28;
		let t36 = live & !t35;
		let mut t37: R<2> = t35;
		if any(&t36) {
			let t38 = ix_on(t36, t0);
			let t39 = ld_u64(x1b as *const u8, t38, 80);
			let t40: R<2>;
			let t41 = bits(&t36);
			if t41.count_ones() <= 2 {
				let t42 = words4(t39);
				let t43 = words2(x2);
				let mut t44 = [0u32; 8];
				let mut t45 = t41;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i112c079a76b89b28(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j]);
					t44[j] = vgetq_lane_u32::<0>(t46[0]);
				}
				t40 = regs2(t44);
			} else {
				t40 = ibb12e493d48becfb(l, lid0, t36, t39, x2);
			}
			let t47 = splat(0i32 as u32);
			let t48: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t40[r]), vreinterpretq_s32_u32(t47[r]))));
			t37 = bsl_r(t36, t48, t37);
		}
		let t49 = live & t37;
		{
			let t50 = splat(4294967295u32);
			res = bsl_r(t49, t50, res);
			live = live & !t49;
		}
		if any(&live) {
			let t51 = ix_on(live, t0);
			let t52 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = ix_on(live, t0);
			let t54 = ld_u64(x1b as *const u8, t53, 80);
			let t55 = ix_on(live, t0);
			let t56 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t55, 80);
			let t57 = i5b99631acf0fe6b0(l, lid0, live, x0b, x0i, t52, t54, x2, t56);
			x4 = i19f7e5894b078bf6(l, lid0, live, t57.as_ptr() as *const u8, 0u32);
			let mut t58 = live;
			loop {
				let t59 = splat(4294967295u32);
				let t60 = cne_r(x4, t59);
				t58 = t58 & t60;
				if !any(&t58) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t61 = t58;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t62, 80);
					let t64 = splat(x6);
					let t65 = clt_r(t64, t63);
					let t66 = t65 & x5;
					t61 = t61 & t66;
					if !any(&t61) { break; }
					let t67 = splat(x6);
					let t68 = ie8e3c64f64f3d5a7(l, lid0, t61, (t57.as_ptr() as *const u8).wrapping_add(184u64 as usize), 0u32, x4, t67);
					let t69 = ix_on(t61, t0);
					let t70 = ld_u64(x1b as *const u8, t69, 80);
					let t71: R<4>;
					let t72 = bits(&t61);
					if t72.count_ones() <= 2 {
						let t73 = words4(t70);
						let t74 = words2(x2);
						let mut t75 = [0u32; 16];
						let mut t76 = t72;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x6);
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t71 = regs4(t75);
					} else {
						let t79 = splat(x6);
						t71 = i1c5ec8f209decd30(l, lid0, t61, t70, x2, t79);
					}
					let t80 = eq64(t68, t71);
					x5 = bsl_r(t61, t80, x5);
					let t81 = t61 & live;
					let t82 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t83 = t58 & x5;
				{
					res = bsl_r(t83, x4, res);
					live = live & !t83;
				}
				let t84 = t58 & live;
				x4 = i19f7e5894b078bf6(l, lid0, t84, t57.as_ptr() as *const u8, 0u32);
				t58 = t58 & live;
			}
			if any(&live) {
				let t85 = splat(4294967295u32);
				res = bsl_r(live, t85, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wave_filter_scan_inner`.
pub(super) unsafe fn ib4e3e08c5cd6c2b4(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: *const u8 = core::ptr::null();
	let mut x46: *const u8 = core::ptr::null();
	let mut x47: *const u8 = core::ptr::null();
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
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
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = ib088d4c63183690b(l, lid0, live, x34);
		x36 = 0u32;
		x37 = 0u32;
		x38 = 0u32;
		x39 = i6c8d9ff3a92adc0d(l, lid0, live, x33);
		x40 = (arg2 as *const u32).read_unaligned();
		x41 = 0u32;
		't12: loop {
			if !(x41 < x35) { break; }
			't13: {
				let t14 = i42df9b8a8d868343(l, lid0, live, x34, x41, 3u32);
				x42 = (x34.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x42).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't13;
				}
				let t15 = i9568d7140582a59f(l, lid0, live, x33, x34, x41, x40);
				if t15 {
					x37 = x37.wrapping_add(x42 & 268435455u32);
				} else {
					x36 = x36.wrapping_add(x42 & 268435455u32);
					let t16 = x38;
					x38 = x38.wrapping_add(1u32);
				}
			}
			let t17 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		let t18: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t18 = 0u32;
		} else {
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t18 = ib088d4c63183690b(l, lid0, live, t19);
		}
		x43 = t18;
		let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x44 = ib088d4c63183690b(l, lid0, live, t20);
		let t21: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x43.wrapping_add(x36))) as u64;
		let t22 = i6da19d5d55f35905(l, lid0, live, arg5, 4u32, t21);
		if !(t22) {
			return;
		}
		let t23: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x44.wrapping_add(x37))) as u64;
		let t24 = i6da19d5d55f35905(l, lid0, live, arg5, 7u32, t23);
		if !(t24) {
			return;
		}
		x45 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x48 = x43;
		x49 = x44;
		x50 = 0u32;
		't25: loop {
			if !(x50 < x35) { break; }
			't26: {
				let t27 = i42df9b8a8d868343(l, lid0, live, x34, x50, 3u32);
				x51 = (x34.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x51).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i9568d7140582a59f(l, lid0, live, x33, x34, x50, x40);
				if t28 {
					let t29 = i42df9b8a8d868343(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x49);
					x49 = x49.wrapping_add(x51 & 268435455u32);
				} else {
					let t30 = i42df9b8a8d868343(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x48);
					x48 = x48.wrapping_add(x51 & 268435455u32);
				}
			}
			let t31 = x50;
			x50 = x50.wrapping_add(1u32);
		}
		(x45.wrapping_add(320usize) as *mut u32).write_unaligned(x48);
		(x45.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x46.wrapping_add(320usize) as *mut u32).write_unaligned(x49);
		(x46.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
	}
}

/// `enc_field_bits`.
pub(super) unsafe fn ib55ed740cc84e7d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x3[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x3[r])));
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<2> = lo(x1);
	let t5 = x0 + cat_w(t4, Z2);
	let t6 = ge64(x4, t5);
	let t7 = t3 | t6;
	let t8 = live & t7;
	{
		let t9 = splat64(0u64);
		res = bsl_w(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z4;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = x0 - x4;
			let t15: R<2> = lo(t14);
			let t16: R<2> = lo(t15);
			let t17 = shlv64(x2, t16);
			t11 = bsl_w(t12, t17, t11);
		}
		{
			let t18 = x4 - x0;
			let t19: R<2> = lo(t18);
			let t20: R<2> = lo(t19);
			let t21 = shrv64(x2, t20);
			t11 = bsl_w(t13, t21, t11);
		}
		res = bsl_w(live, t11, res);
		live = live & !live;
	}
	res
}

/// `phase_bloom_clear`.
#[inline]
pub(super) unsafe fn ib56377f40ef8da28(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
	let mut live = splat(u32::MAX);
	let t0 = i86be5c68b4e5ff9a(l, lid0, splat(u32::MAX), (x2.wrapping_add(220usize) as *const u32).read_unaligned());
	let t1 = i0364c46fd3f8f4b1(l, lid0, splat(u32::MAX), x1, (x0.wrapping_add(184usize) as *const *const u8).read_unaligned(), t0, x3);
	(x1.wrapping_add((t1 as u64) as usize) as *mut u64).write_unaligned(0u64);
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn ib57f99687e8261dd(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i5158109519dc2e41(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i5158109519dc2e41(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `delta_net_of`.
pub(super) unsafe fn ib5d0e83ece061d1d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 352);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = ie8e3c64f64f3d5a7(l, lid0, t0, x1b, x1i, x2, t6);
		let t8 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t7)))));
		x3 = bsl_w(t0, t8, x3);
		let t9 = t0 & live;
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x3 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
	let t11 = iota(x0i);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0b as *const u8, t12, 80);
	x5 = i225409e879c226f2(l, lid0, live, t13);
	let t14 = addrs_w(x5, live);
	let t15 = ix_on(live, t11);
	let t16 = ld_u64(x0b as *const u8, t15, 80);
	let t17 = t16 + splat64(632u64);
	x6 = lda_u32(t17, live);
	let t18: R<2> = lo(x3);
	x7 = t18 & x6;
	let mut t19 = live;
	loop {
		let t20 = splat(if true { u32::MAX } else { 0 });
		t19 = t19 & t20;
		if !any(&t19) { break; }
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t22: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t23 = cat_w(t21, t22);
		let t24 = x5 + t23;
		x8 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t19)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t24)))));
		let t25 = Z2;
		let t26 = ceq_r(x8, t25);
		let t27 = t19 & t26;
		{
			let t28 = splat(0i32 as u32);
			res = bsl_r(t27, t28, res);
			live = live & !t27;
		}
		let t29 = t19 & live;
		if any(&t29) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t30 = t29;
			loop {
				let t31 = iota(x1i);
				let t32 = ix_on(t30, t31);
				let t33 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t32, 352);
				let t34 = splat(x10);
				let t35 = clt_r(t34, t33);
				let t36 = t35 & x9;
				t30 = t30 & t36;
				if !any(&t30) { break; }
				let t37 = ix_on(t30, t11);
				let t38 = ld_u64(x0b as *const u8, t37, 80);
				let t39 = splat(1u32);
				let t40 = x8 - t39;
				let t41: R<4>;
				let t42 = bits(&t30);
				if t42.count_ones() <= 2 {
					let t43 = words4(t38);
					let t44 = words2(t40);
					let mut t45 = [0u32; 16];
					let mut t46 = t42;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], x10);
						let t48: u64 = t47 as u64;
						t45[j] = t48 as u32;
						t45[8 + j] = (t48 >> 32) as u32;
					}
					t41 = regs4(t45);
				} else {
					let t49 = splat(x10);
					t41 = i1c5ec8f209decd30(l, lid0, t30, t38, t40, t49);
				}
				let t50 = splat(x10);
				let t51 = ie8e3c64f64f3d5a7(l, lid0, t30, x1b, x1i, x2, t50);
				let t52 = eq64(t41, t51);
				x9 = bsl_r(t30, t52, x9);
				let t53 = t30 & live;
				let t54 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t55 = t29 & x9;
			if any(&t55) {
				let t56 = ix_on(t55, t11);
				let t57 = ld_u64(x0b as *const u8, t56, 80);
				let t58: R<2>;
				let t59 = bits(&t55);
				if t59.count_ones() <= 2 {
					let t60 = words4(t57);
					let t61 = words2(x7);
					let mut t62 = [0u32; 8];
					let mut t63 = t59;
					while t63 != 0 {
						let j = t63.trailing_zeros() as usize;
						t63 &= t63 - 1;
						let t64 = ic972f38fd6cce83b(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j]);
						t62[j] = vgetq_lane_u32::<0>(t64[0]);
					}
					t58 = regs2(t62);
				} else {
					t58 = if431cad0e85a9ac9(l, lid0, t55, t57, x7);
				}
				res = bsl_r(t55, t58, res);
				live = live & !t55;
			}
		}
		let t65 = t19 & live;
		let t66 = splat(1u32);
		let t67 = x7 + t66;
		x7 = t67 & x6;
		t19 = t19 & live;
	}
	res
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn ib617a4591375b624(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t7 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(184usize) as *const *const u8).read_unaligned());
		let t12 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t13 = i86be5c68b4e5ff9a(l, lid0, live, t12);
		t4 = i77d0fa05e70b412e(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `key_cols`.
pub(super) unsafe fn ib6313ba01898da2a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x2 = splat64(0u64);
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = t3;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = words4(x0);
				let mut x0_j: *const u8 = ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8;
				let t6 = words2(x1);
				let mut x1_j: u32 = t6[j];
				let t7 = words4(x2);
				let mut x2_j: u64 = (t7[8 + j] as u64) << 32 | t7[j] as u64;
				let mut x3_j: u32 = x3;
				loop {
					if !(x3_j < x1_j) { break; }
					x2_j = x2_j | ((x0_j.wrapping_add((48u32.wrapping_add(x3_j) as u64) as usize) as *const u8).read_unaligned() as u64).wrapping_shl((4u32.wrapping_mul(x3_j) as u64) as u32);
					let t8 = x3_j;
					x3_j = x3_j.wrapping_add(1u32);
				}
				let mut t9 = words4(x2);
				t9[j] = x2_j as u32;
				t9[8 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs4(t9);
			}
			break;
		}
		let t10 = x0 + splat64(48u32.wrapping_add(x3) as u64);
		let t11 = lda_u8(t10, t0);
		let t12: R<2> = lo(t11);
		let t13 = shl64(cat_w(t12, Z2), (4u32.wrapping_mul(x3) as u64) as u32);
		let t14 = x2 | t13;
		x2 = bsl_w(t0, t14, x2);
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `rl_cell`.
pub(super) unsafe fn ib633f134541deefd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x6 = i193d88961943e24a(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x6, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = i93cdd27fd2fd2c9e(l, lid0, t2, x0, x3, x4, x6);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i93cdd27fd2fd2c9e(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = bsl_w(live, t5, x7[t6]);
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<2>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = words4(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			t8 = iac98e9ce7091c25a(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = if60271f569fe9473(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16 = !t15;
		let t17 = live & t16;
		{
			let t18 = splat64(0i64 as u64);
			res = bsl_w(t17, t18, res);
			live = live & !t17;
		}
		if any(&live) {
			let t19: R<4>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words2(x9[0]);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t21[j]);
					let t25: u64 = t24 as usize as u64;
					t22[j] = t25 as u32;
					t22[8 + j] = (t25 >> 32) as u32;
				}
				t19 = regs4(t22);
			} else {
				t19 = i81357dfff88ca4fe(l, lid0, live, x0, x9[0]);
			}
			let t26 = splat(324u32);
			let t27 = x9[1] + t26;
			let t28: R<2> = lo(t27);
			let t29 = t19 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, live);
			let t31 = cat_w(lo(t30), Z2);
			res = bsl_w(live, t31, res);
			live = live & !live;
		}
	}
	res
}

/// `seq_b`.
pub(super) unsafe fn ib6441c6d05f1949b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ic93a6a85e86a1c42(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = ifd164391b4825da7(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn ib653ca017936d98e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = i55960337b6d63dc8(l, lid0, t0, x1b, x1i, x2, t5);
		let t7 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t6)))));
		x3 = bsl_w(t0, t7, x3);
		let t8 = t0 & live;
		let t9 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x3 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
	x5 = i72350347cc867eff(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t10: R<2> = lo(x3);
	let t11 = splat(x6);
	x7 = t10 & t11;
	let mut t12 = live;
	loop {
		let t13 = splat(if true { u32::MAX } else { 0 });
		t12 = t12 & t13;
		if !any(&t12) { break; }
		x8 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t12)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 8>(x5 as usize, ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7))))));
		let t14 = Z2;
		let t15 = ceq_r(x8, t14);
		let t16 = t12 & t15;
		{
			let t17 = splat(0i32 as u32);
			res = bsl_r(t16, t17, res);
			live = live & !t16;
		}
		let t18 = t12 & live;
		if any(&t18) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t19 = t18;
			loop {
				let t20 = ix_on(t19, x1i);
				let t21 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t20, 80);
				let t22 = splat(x10);
				let t23 = clt_r(t22, t21);
				let t24 = t23 & x9;
				t19 = t19 & t24;
				if !any(&t19) { break; }
				let t25 = splat(1u32);
				let t26 = x8 - t25;
				let t27: R<4>;
				let t28 = bits(&t19);
				if t28.count_ones() <= 2 {
					let t29 = words2(t26);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a0, t29[j], x10);
						let t33: u64 = t32 as u64;
						t30[j] = t33 as u32;
						t30[8 + j] = (t33 >> 32) as u32;
					}
					t27 = regs4(t30);
				} else {
					let t34 = splat64(a0 as usize as u64);
					let t35 = splat(x10);
					t27 = i1c5ec8f209decd30(l, lid0, t19, t34, t26, t35);
				}
				let t36 = splat(x10);
				let t37 = i55960337b6d63dc8(l, lid0, t19, x1b, x1i, x2, t36);
				let t38 = eq64(t27, t37);
				x9 = bsl_r(t19, t38, x9);
				let t39 = t19 & live;
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41 = t18 & x9;
			if any(&t41) {
				let t42: R<2>;
				let t43 = bits(&t41);
				if t43.count_ones() <= 2 {
					let t44 = words2(x7);
					let mut t45 = [0u32; 8];
					let mut t46 = t43;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = ic972f38fd6cce83b(l, lid0, splat(u32::MAX), a0, t44[j]);
						t45[j] = vgetq_lane_u32::<0>(t47[0]);
					}
					t42 = regs2(t45);
				} else {
					let t48 = splat64(a0 as usize as u64);
					t42 = if431cad0e85a9ac9(l, lid0, t41, t48, x7);
				}
				res = bsl_r(t41, t42, res);
				live = live & !t41;
			}
		}
		let t49 = t12 & live;
		let t50 = splat(1u32);
		let t51 = x7 + t50;
		let t52 = splat(x6);
		x7 = t51 & t52;
		t12 = t12 & live;
	}
	res
}

/// `sk_page_add`.
pub(super) unsafe fn ib6c1b771b1ad202b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i5bb967b4933df6de(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `clif_f17_side`.
#[inline(never)]
pub(super) unsafe fn ib6c209cf5bbf4463(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x5 = (x1.wrapping_add((24u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x3));
	let t0 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x6 = t0 as u32;
	let t1 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x7 = t1 as u32;
	x8 = x4.checked_div(1024u32).unwrap_or(0);
	let t2 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32.wrapping_mul(x8)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x9 = t2 as u32;
	let t3 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32.wrapping_mul(x8).wrapping_add(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x10 = t3 as u32;
	x11 = x10;
	loop {
		if !(x9 < x10) { break; }
		x12 = x9.wrapping_add(x10).wrapping_shr(1u32 as u32);
		let t4 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x7), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32.wrapping_mul(x12)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
		if ((((t4) as u32)) < (x4)) {
			x9 = x12.wrapping_add(1u32);
		} else {
			x10 = x12;
		}
	}
	let mut t5: bool = x9 < x11;
	if t5 {
		let t6 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x7), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32.wrapping_mul(x9)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
		t5 = (t6 as u32) == x4;
	}
	if t5 {
		let t7 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x7), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32.wrapping_mul(x9).wrapping_add(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
		res = t7 as u32;
		return res;
	}
	res = 0u32;
	return res;
}

/// `delta_key_col`.
pub(super) unsafe fn ib70510015526e4e2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn ib7152969f18dc84c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = i94d9672ba2518313(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `chains_finish_items_inner`.
pub(super) unsafe fn ib75d0f074e41281f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i9ab37cee4d5d30b1(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9ab37cee4d5d30b1(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `rr_entry`.
pub(super) unsafe fn ib76ba3500ddd1a57(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = x0 + splat64(8u64);
	let t6 = lda_u64(t5, live);
	let t7 = i471cda8025804560(l, lid0, live, t3, t4, t6, x1);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(336u32);
	let t11 = t10 + t9;
	let t12: R<2> = lo(t11);
	let t13 = t1 + cat_w(t12, Z2);
	res = lda_u32(t13, live);
	return res;
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn ib76c9c4a34ea3454(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x40 = [0u8; 5200];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x37_0: u64 = 0;
	let mut x37_8: i64 = 0;
	let [mut x43, mut x46, mut x49, mut x50_0, mut x50_4] = [Z2; 5];
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_0 = (arg2 as *const u64).read_unaligned();
	x37_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x38 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x41 = i8baae3bcccebc9e6(l, lid0, t0.as_ptr(), x37_0 as u32, x40.as_mut_ptr() as *const u8);
	x42 = i2f8ba3661375c634(l, lid0, x38);
	let t16 = Z2;
	x43 = t16;
	x44 = x30;
	loop {
		let t17 = iota(x44);
		let t18 = splat(x42);
		let t19 = clt_r(t17, t18);
		if !all(&t19) { break; }
		let t20 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x38, x44);
		let t21 = i18207b7bb71575da(l, lid0, splat(u32::MAX), x40.as_mut_ptr() as *const u8, x41, t20, 0u64 as u64 as usize as *const u8, t16, 0i32);
		x43 = x43 + t21;
		x44 = x44.wrapping_add(x31);
	}
	let mut t22 = live;
	loop {
		let t23 = iota(x44);
		let t24 = splat(x42);
		let t25 = clt_r(t23, t24);
		t22 = t22 & t25;
		if !any(&t22) { break; }
		let t26: R<4>;
		let t27 = bits(&t22);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ic7474d6b40a5db1b(l, lid0, x38, x44.wrapping_add(j as u32));
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = regs4(t28);
		} else {
			t26 = i5b44927bd5e820af(l, lid0, t22, x38, x44);
		}
		let t32 = i18207b7bb71575da(l, lid0, t22, x40.as_mut_ptr() as *const u8, x41, t26, 0u64 as u64 as usize as *const u8, t16, 0i32);
		let t33 = x43 + t32;
		x43 = bsl_r(t22, t33, x43);
		let t34 = t22 & live;
		x44 = x44.wrapping_add(x31);
	}
	let t35 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x43, x30, x31, shared);
	x43 = splat(t35);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t36 = iota(x30);
		let t37 = ceq_r(t36, t16);
		let t38 = live & t37;
		{
			let t39 = splat64(x39 as usize as u64);
			let t40 = i40237ba8c1f6ecbd(l, lid0, t38, t39, x43);
			let t41 = bits(&t38);
			if t41 != 0 {
			    let j = 31 - t41.leading_zeros() as usize;
			    (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t40)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x45 = (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x46 = t16;
	if ((x45) == (4294967295u32)) {
		return;
	}
	x47 = 0u32;
	loop {
		if !(x47 < x42) { break; }
		x48 = x30.wrapping_add(x47);
		let t42 = iota(x48);
		let t43 = splat(x42);
		let t44 = clt_r(t42, t43);
		let mut t45 = Z2;
		let t46 = !t44;
		if any(&t44) {
			let t47: R<4>;
			let t48 = bits(&t44);
			if t48.count_ones() <= 2 {
				let mut t49 = [0u32; 16];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = ic7474d6b40a5db1b(l, lid0, x38, x48.wrapping_add(j as u32));
					let t52: u64 = t51 as u64;
					t49[j] = t52 as u32;
					t49[8 + j] = (t52 >> 32) as u32;
				}
				t47 = regs4(t49);
			} else {
				t47 = i5b44927bd5e820af(l, lid0, t44, x38, x48);
			}
			let t53 = i18207b7bb71575da(l, lid0, t44, x40.as_mut_ptr() as *const u8, x41, t47, 0u64 as u64 as usize as *const u8, t16, 0i32);
			t45 = bsl_r(t44, t53, t45);
		}
		{
			t45 = bsl_r(t46, t16, t45);
		}
		x49 = t45;
		let t54 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), x49, x30, x31, shared);
		let t55 = iota(0u32);
		x50_0 = ld_u32((t54.as_ptr() as *const u8) as *const u8, t55, 8);
		x50_4 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(4) as *const u8, t55, 8);
		let t56 = cne_r(x49, t16);
		if any(&t56) {
			let t57: R<4>;
			let t58 = bits(&t56);
			if t58.count_ones() <= 2 {
				let mut t59 = [0u32; 16];
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = ic7474d6b40a5db1b(l, lid0, x38, x48.wrapping_add(j as u32));
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t57 = regs4(t59);
			} else {
				t57 = i5b44927bd5e820af(l, lid0, t56, x38, x48);
			}
			let t63 = splat(x45);
			let t64 = t63 + x46;
			let t65 = t64 + x50_0;
			let t66 = i18207b7bb71575da(l, lid0, t56, x40.as_mut_ptr() as *const u8, x41, t57, x39, t65, x37_8 as i32);
		}
		x46 = x46 + x50_4;
		x47 = x47.wrapping_add(x31);
	}
}

/// `wv_cout`.
#[inline]
pub(super) unsafe fn ib7881df4cd8d09fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x3);
	let t1 = ieb6d55c18f642f8f(l, lid0, live, x0, x1, x2, t0, x4);
	let t2 = splat64(x1 as usize as u64);
	let t3 = iac98e9ce7091c25a(l, lid0, live, t2, t1, 4u32);
	res = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(7u32))));
	return res;
}

/// `rel_claim_rows`.
pub(super) unsafe fn ib78f927566146bf8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = x3 + t0;
	let t1 = splat(8u32);
	let t2 = x5 + t1;
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5 = x5 + t4;
	let t6 = ix_on(live, t5);
	x7 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = splat(24u32);
	let t8 = x5 + t7;
	let t9 = splat64(x0 as usize as u64);
	x8 = i1c43e472eaa43ec5(l, lid0, live, t9, t8, 8u32);
	let t10 = splat(12u32);
	let t11 = x5 + t10;
	let t12 = ix_on(live, t11);
	x9 = ld_u32(x0 as *const u8, t12, 1);
	let mut t13 = live;
	loop {
		let t14: R<4>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x9);
			let t17 = words2(x6);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t16[j], t17[j]);
				let t21: u64 = t20;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t14 = regs4(t18);
		} else {
			t14 = ic32376666e416898(l, lid0, t13, x9, x6);
		}
		let t22: R<2> = lo(x4);
		let t23 = lt64(t14, cat_w(t22, Z2));
		t13 = t13 & t23;
		if !any(&t13) { break; }
		let t24: R<4>;
		let t25 = bits(&t13);
		if t25.count_ones() <= 2 {
			let t26 = words2(x9);
			let t27 = words2(x6);
			let mut t28 = [0u32; 16];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = iee58707c3c356a0e(l, lid0, splat(u32::MAX), t26[j], t27[j]);
				let t31: u64 = t30;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t24 = regs4(t28);
		} else {
			t24 = i7854d5b16008f027(l, lid0, t13, x9, x6);
		}
		x10 = lo(t24);
		x11 = 0u32;
		let mut t32 = t13;
		loop {
			let t33 = splat(x11);
			let t34 = clt_r(t33, x7);
			t32 = t32 & t34;
			if !any(&t32) { break; }
			let t35 = splat(x11.wrapping_mul(776u32));
			x12 = x8 + t35;
			let t36 = Z2;
			let t37 = x12 + t36;
			let t38 = ix_on(t32, t37);
			let t39 = ld_u32(x0 as *const u8, t38, 1);
			x13 = x10 * t39;
			let t40 = splat(16384u32);
			let t41 = cge_r(x13, t40);
			let mut t42 = Z2;
			let t43 = t32 & t41;
			let t44 = t32 & !t41;
			{
				t42 = bsl_r(t43, t40, t42);
			}
			{
				let t45 = splat(64u32);
				t42 = bsl_r(t44, t45, t42);
			}
			x14 = i112efd64e3ee41a7(l, lid0, t32, arg5, x2, x13, t42);
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(x14, t46);
			let t48 = t32 & t47;
			{
				let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t48, t49, res);
				live = live & !t48;
			}
			let t50 = t32 & live;
			if any(&t50) {
				let t51: R<2> = lo(x14);
				let t52: R<2> = lo(x12);
				let t53 = cat_w(t51, Z2) - cat_w(t52, Z2);
				let t54 = x12 + t1;
				let t55 = t1 * x9;
				let t56 = t54 + t55;
				let t57 = words2(t56);
				stj_u64(t50, t53, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
			}
			let t58 = t32 & live;
			let t59 = x11;
			x11 = x11.wrapping_add(1u32);
			t32 = t32 & live;
		}
		let t60 = t13 & live;
		if any(&t60) {
			let t61 = splat(1u32);
			let t62 = x9 + t61;
			let t63 = x5 + t10;
			let t64 = words2(t63);
			stj_u32(t60, t62, |j| (x0 as *mut u8).add(t64[j] as usize * 1));
			let t65 = x9 + t61;
			let t66: R<4>;
			let t67 = bits(&t60);
			if t67.count_ones() <= 2 {
				let t68 = words2(t65);
				let t69 = words2(x6);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t68[j], t69[j]);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				t66 = ic32376666e416898(l, lid0, t60, t65, x6);
			}
			let t74: R<2> = lo(t66);
			let t75 = splat(4u32);
			let t76 = x5 + t75;
			let t77 = words2(t76);
			stj_u32(t60, t74, |j| (x0 as *mut u8).add(t77[j] as usize * 1));
		}
		let t78 = t13 & live;
		let t79 = splat(1u32);
		let t80 = x9 + t79;
		let t81 = x9;
		x9 = t80;
		t13 = t13 & live;
	}
	if any(&live) {
		let t82 = Z2;
		let t83 = x5 + t82;
		let t84 = ix_on(live, t83);
		let t85 = ld_u32(x0 as *const u8, t84, 1);
		let t86 = t85 + x4;
		let t87 = words2(t83);
		stj_u32(live, t86, |j| (x0 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t88, res);
		live = live & !live;
	}
	res
}

/// `consolidate_enckeys_items_n`.
pub(super) unsafe fn ib795dca66df8b882(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `wave_join_count_inner`.
pub(super) unsafe fn ib7b5b76eef0887a8(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let [mut x35, mut x37] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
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
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i6e2333e4d98b90e2(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 2u32);
		let t13 = splat(4294967295u32);
		let t14 = ceq_r(x35, t13);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i3155d5f1660c1e67(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z2;
			x37 = i640b85936849fe70(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 2u32, t23, t24);
			let t25 = splat(536870912u32);
			let t26 = t25 | x37;
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i3440cf059c1b5924(l, lid0, live, t27, t1, t28);
			let t30 = words2(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `xt_of`.
pub(super) unsafe fn ib7be403ab6eb630b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<2>, x5: *const u8) -> [[u8; 256]; 8] {
	let mut x6 = [[0u8; 256]; 8];
	let mut live = k;
	let mut res: [[u8; 256]; 8] = [[0u8; 256]; 8];
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::copy(x0, ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256)) as *mut u8, 176); } }
	let t1 = splat64(x1 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t3[j] as usize * 256));
	let t4 = splat64(x2 as usize as u64);
	let t5 = words2(t2);
	stj_u64(live, t4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t5[j] as usize * 256));
	let t6 = splat64(x3 as usize as u64);
	let t7 = words2(t2);
	stj_u64(live, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t7[j] as usize * 256));
	let t8 = words2(t2);
	stj_u32(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(200u64 as usize) as *mut u8).add(t8[j] as usize * 256));
	let t9 = words2(live);
	for j in 0..8 { if t9[j] != 0 { core::ptr::copy(x5, ((x6.as_mut_ptr() as *const u8).wrapping_add(208u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256)) as *const [u8; 256]).read_unaligned(); } }
	return res;
}

/// `uglycl_op`.
pub(super) unsafe fn ib822cb8e5903bb85(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = x1 + x2;
			return res;
		}
		if t0 <= 1u32 {
			res = x1 - x2;
			return res;
		}
		if t0 <= 2u32 {
			res = x1 * x2;
			return res;
		}
		if t0 <= 3u32 {
			let t2 = Z2;
			let t3 = ceq_r(x2, t2);
			let mut t4 = Z2;
			let t5 = live & t3;
			let t6 = live & !t3;
			{
				t4 = bsl_r(t5, t2, t4);
			}
			{
				let mut t7x = [0u32; 8];
				let mut t7y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
				let t8: R<2> = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
				t4 = bsl_r(t6, t8, t4);
			}
			res = t4;
			return res;
		}
		if t0 <= 4u32 {
			let t9 = Z2;
			let t10 = ceq_r(x2, t9);
			let mut t11 = Z2;
			let t12 = live & t10;
			let t13 = live & !t10;
			{
				t11 = bsl_r(t12, t9, t11);
			}
			{
				let mut t14x = [0u32; 8];
				let mut t14y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_div(t14y[j] as u32).unwrap_or(0) as u32; }
				let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
				let mut t16x = [0u32; 8];
				let mut t16y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t16x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t16y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t16x[j] = (t16x[j] as u32).checked_rem(t16y[j] as u32).unwrap_or(0) as u32; }
				let t17: R<2> = R([vld1q_u32(t16x.as_ptr().add(0)), vld1q_u32(t16x.as_ptr().add(4))]);
				let t18 = cne_r(t17, t9);
				let mut t19 = Z2;
				let t20 = t13 & t18;
				let t21 = t13 & !t18;
				{
					let t22 = splat(1u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					t19 = bsl_r(t21, t9, t19);
				}
				let t23 = t15 + t19;
				t11 = bsl_r(t13, t23, t11);
			}
			res = t11;
			return res;
		}
		if t0 <= 5u32 {
			let t24 = clt_r(x1, x2);
			let mut t25 = Z2;
			let t26 = live & t24;
			let t27 = live & !t24;
			{
				t25 = bsl_r(t26, x1, t25);
			}
			{
				t25 = bsl_r(t27, x2, t25);
			}
			res = t25;
			return res;
		}
		if t0 <= 6u32 {
			let t28 = cgt_r(x1, x2);
			let mut t29 = Z2;
			let t30 = live & t28;
			let t31 = live & !t28;
			{
				t29 = bsl_r(t30, x1, t29);
			}
			{
				t29 = bsl_r(t31, x2, t29);
			}
			res = t29;
			return res;
		}
		if t0 <= 7u32 {
			let t32 = clt_r(x1, x2);
			let mut t33 = Z2;
			let t34 = live & t32;
			let t35 = live & !t32;
			{
				let t36 = splat(1u32);
				t33 = bsl_r(t34, t36, t33);
			}
			{
				let t37 = Z2;
				t33 = bsl_r(t35, t37, t33);
			}
			res = t33;
			return res;
		}
		if t0 <= 8u32 {
			let t38 = cle_r(x1, x2);
			let mut t39 = Z2;
			let t40 = live & t38;
			let t41 = live & !t38;
			{
				let t42 = splat(1u32);
				t39 = bsl_r(t40, t42, t39);
			}
			{
				let t43 = Z2;
				t39 = bsl_r(t41, t43, t39);
			}
			res = t39;
			return res;
		}
		if t0 <= 9u32 {
			let t44 = ceq_r(x1, x2);
			let mut t45 = Z2;
			let t46 = live & t44;
			let t47 = live & !t44;
			{
				let t48 = splat(1u32);
				t45 = bsl_r(t46, t48, t45);
			}
			{
				let t49 = Z2;
				t45 = bsl_r(t47, t49, t45);
			}
			res = t45;
			return res;
		}
		if t0 <= 10u32 {
			let t50 = cne_r(x1, x2);
			let mut t51 = Z2;
			let t52 = live & t50;
			let t53 = live & !t50;
			{
				let t54 = splat(1u32);
				t51 = bsl_r(t52, t54, t51);
			}
			{
				let t55 = Z2;
				t51 = bsl_r(t53, t55, t51);
			}
			res = t51;
			return res;
		}
		if t0 <= 11u32 {
			let t56 = cgt_r(x1, x2);
			let mut t57 = Z2;
			let t58 = live & t56;
			let t59 = live & !t56;
			{
				let t60 = splat(1u32);
				t57 = bsl_r(t58, t60, t57);
			}
			{
				let t61 = Z2;
				t57 = bsl_r(t59, t61, t57);
			}
			res = t57;
			return res;
		}
		if t0 <= 12u32 {
			let t62 = cge_r(x1, x2);
			let mut t63 = Z2;
			let t64 = live & t62;
			let t65 = live & !t62;
			{
				let t66 = splat(1u32);
				t63 = bsl_r(t64, t66, t63);
			}
			{
				let t67 = Z2;
				t63 = bsl_r(t65, t67, t63);
			}
			res = t63;
			return res;
		}
		if t0 <= 13u32 {
			let t68 = Z2;
			let t69 = cne_r(x1, t68);
			let t70 = cne_r(x2, t68);
			let t71 = t69 & t70;
			let mut t72 = Z2;
			let t73 = live & t71;
			let t74 = live & !t71;
			{
				let t75 = splat(1u32);
				t72 = bsl_r(t73, t75, t72);
			}
			{
				t72 = bsl_r(t74, t68, t72);
			}
			res = t72;
			return res;
		}
		if t0 <= 14u32 {
			let t76 = Z2;
			let t77 = cne_r(x1, t76);
			let t78 = cne_r(x2, t76);
			let t79 = t77 | t78;
			let mut t80 = Z2;
			let t81 = live & t79;
			let t82 = live & !t79;
			{
				let t83 = splat(1u32);
				t80 = bsl_r(t81, t83, t80);
			}
			{
				t80 = bsl_r(t82, t76, t80);
			}
			res = t80;
			return res;
		}
		if t0 <= 15u32 {
			res = Z2;
			return res;
		}
	}
	res
}

